package instructions_test

import (
	"bytes"
	"context"
	"encoding/json"
	"strings"
	"testing"
	"time"

	"github.com/dexnore/lumet/instructions"
	"github.com/dexnore/lumet/instructions/add"
	dfcopy "github.com/dexnore/lumet/instructions/copy"
	"github.com/dexnore/lumet/instructions/from"
	"github.com/dexnore/lumet/instructions/healthcheck"
	"github.com/dexnore/lumet/instructions/run"
	"github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/frontend/dockerfile/parser"
	"github.com/moby/buildkit/solver/pb"
	dockerspec "github.com/moby/docker-image-spec/specs-go/v1"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
)

func TestFullMultiStagePipeline(t *testing.T) {
	ctx := context.Background()
	epoch := time.Date(2026, 1, 1, 0, 0, 0, 0, time.UTC)
	var trace bytes.Buffer

	// Stage 1: builder
	builder, err := instructions.BuildStage(ctx, []instructions.Instruction{
		instructions.GlobalArg(instructions.ArgDefault("GO_VERSION", "1.23")),
		instructions.From("golang:${GO_VERSION}", from.Options{As: "builder"}),
		instructions.Workdir("/src"),
		instructions.Env(instructions.Pair("CGO_ENABLED", "0"), instructions.Pair("APP_ENV", "prod")),
		instructions.Copy(
			dfcopy.Merge(
				dfcopy.Src("go.mod", "go.sum"),
				dfcopy.String("version.txt", "1.0.0"),
			),
			dfcopy.Dest("./"),
			dfcopy.Options{},
		),
		instructions.Run(
			run.Exec("go", "build", "-o", "/out/app", "./..."),
			run.Options{
				Mounts: []run.Mount{
					run.CacheMount("/go/pkg/mod", run.CacheID("gomod"), run.Sharing(run.SharingLocked)),
					run.SecretMount("npmrc", run.Target("/root/.npmrc"), run.Required()),
					run.SSHMount(),
				},
				Network: run.NetworkNone,
			},
		),
	},
		instructions.WithEpoch(&epoch),
		instructions.WithWriter(&trace),
		instructions.WithCacheIDNamespace("lumet-test"),
	)
	if err != nil {
		t.Fatalf("builder stage failed: %v", err)
	}

	if builder.Image.Config.WorkingDir != "/src" {
		t.Fatalf("expected WorkingDir /src, got %q", builder.Image.Config.WorkingDir)
	}
	if _, ok := builder.CtxPaths["/go.mod"]; !ok {
		t.Fatalf("expected /go.mod in CtxPaths, got %v", builder.CtxPaths)
	}
	if _, ok := builder.Secrets["npmrc"]; !ok {
		t.Fatalf("expected secret npmrc to be tracked")
	}
	if _, ok := builder.SSH["default"]; !ok {
		t.Fatalf("expected default ssh socket to be tracked")
	}

	// Stage 2: final runtime stage using NewStage()
	final := builder.NewStage()
	if err := instructions.ApplyAll(ctx, final,
		instructions.FromScratch(from.Options{As: "runtime"}),
		instructions.Maintainer("Lumet Team"),
		instructions.Label(instructions.Pair("org.opencontainers.image.title", "lumet-app")),
		instructions.Copy(
			dfcopy.Src("/out/app"),
			dfcopy.Dest("/app"),
			dfcopy.Options{From: "builder", Chmod: "0755", Chown: "1000:1000"},
		),
		instructions.Expose("8080", "9090-9091/udp"),
		instructions.Volume("/data", "/tmp/cache"),
		instructions.UnsetVolume("/tmp/cache"),
		instructions.User("1000:1000"),
		instructions.StopSignal("SIGTERM"),
		instructions.Healthcheck(healthcheck.Options{
			Test:     healthcheck.Cmd("/app", "health"),
			Interval: 10 * time.Second,
			Timeout:  2 * time.Second,
			Retries:  3,
		}),
		instructions.Entrypoint("/app"),
		instructions.Cmd("--serve"),
	); err != nil {
		t.Fatalf("runtime stage failed: %v", err)
	}

	// Verify OCI Image config
	if final.Image.Author != "Lumet Team" {
		t.Errorf("unexpected Author: %q", final.Image.Author)
	}
	if final.Image.Config.Labels["org.opencontainers.image.title"] != "lumet-app" {
		t.Errorf("missing label")
	}
	for _, p := range []string{"8080/tcp", "9090/udp", "9091/udp"} {
		if _, ok := final.Image.Config.ExposedPorts[p]; !ok {
			t.Errorf("expected exposed port %s", p)
		}
	}
	if _, ok := final.Image.Config.Volumes["/data"]; !ok {
		t.Errorf("expected /data volume")
	}
	if _, ok := final.Image.Config.Volumes["/tmp/cache"]; ok {
		t.Errorf("expected /tmp/cache volume to be unset")
	}
	if final.Image.Config.StopSignal != "SIGTERM" {
		t.Errorf("unexpected StopSignal: %q", final.Image.Config.StopSignal)
	}
	if final.Image.Config.Healthcheck == nil || final.Image.Config.Healthcheck.Retries != 3 {
		t.Errorf("unexpected Healthcheck: %+v", final.Image.Config.Healthcheck)
	}
	if len(final.Image.Config.Entrypoint) != 1 || final.Image.Config.Entrypoint[0] != "/app" {
		t.Errorf("unexpected Entrypoint: %v", final.Image.Config.Entrypoint)
	}
	if len(final.Image.Config.Cmd) != 1 || final.Image.Config.Cmd[0] != "--serve" {
		t.Errorf("unexpected Cmd: %v", final.Image.Config.Cmd)
	}

	// Verify LLB Marshal to io.Writer works and has dockerfile command descriptions
	var llbBuf bytes.Buffer
	if err := final.Marshal(ctx, &llbBuf); err != nil {
		t.Fatalf("Marshal failed: %v", err)
	}
	if llbBuf.Len() == 0 {
		t.Fatalf("expected non-empty marshaled LLB")
	}

	def, err := final.LLB.Marshal(ctx)
	if err != nil {
		t.Fatalf("LLB.Marshal failed: %v", err)
	}
	if len(def.Metadata) == 0 {
		t.Fatalf("expected LLB metadata descriptions")
	}
	foundDesc := false
	for _, meta := range def.Metadata {
		if _, ok := meta.Description["com.docker.dockerfile.v1.command"]; ok {
			foundDesc = true
			break
		}
	}
	if !foundDesc {
		t.Errorf("expected com.docker.dockerfile.v1.command in LLB metadata")
	}

	// Verify OCI image config JSON serialization to io.Writer
	var imgBuf bytes.Buffer
	if err := final.WriteImageConfig(&imgBuf); err != nil {
		t.Fatalf("WriteImageConfig failed: %v", err)
	}
	var decoded dockerspec.DockerOCIImage
	if err := json.Unmarshal(imgBuf.Bytes(), &decoded); err != nil {
		t.Fatalf("unmarshaling written image config: %v", err)
	}
	if len(decoded.History) == 0 {
		t.Errorf("expected non-empty OCI history")
	}
}

func TestRunScriptReaderAndAddReader(t *testing.T) {
	ctx := context.Background()
	s := instructions.NewState()

	err := instructions.ApplyAll(ctx, s,
		instructions.From("alpine:3.20", from.Options{}),
		instructions.Arg(instructions.ArgDefault("GREETING", "hello")),
		instructions.Add(
			add.ExpandReader("greet.txt", strings.NewReader("$GREETING world")),
			add.Dest("/etc/greet.txt"),
			add.Options{Chmod: "0644"},
		),
		instructions.Run(
			run.ScriptString("setup.sh", "#!/bin/sh\necho ok\n"),
			run.Options{
				Mounts: []run.Mount{
					run.TmpfsMount("/tmp", run.SizeLimit(64*1024*1024)),
				},
			},
		),
		instructions.Shell("/bin/bash", "-c"),
		instructions.CmdShell("echo $GREETING"),
		instructions.Onbuild("RUN echo downstream"),
	)
	if err != nil {
		t.Fatalf("ApplyAll failed: %v", err)
	}

	if got := s.Image.Config.Cmd; len(got) != 3 || got[0] != "/bin/bash" || got[1] != "-c" || got[2] != "echo $GREETING" {
		t.Errorf("unexpected Cmd with custom SHELL: %v", got)
	}
	if len(s.Image.Config.OnBuild) != 1 || s.Image.Config.OnBuild[0] != "RUN echo downstream" {
		t.Errorf("unexpected OnBuild: %v", s.Image.Config.OnBuild)
	}

	def, err := s.LLB.Marshal(ctx)
	if err != nil {
		t.Fatalf("Marshal failed: %v", err)
	}
	var hasExec bool
	for _, dt := range def.Def {
		var op pb.Op
		if err := op.UnmarshalVT(dt); err == nil && op.GetExec() != nil {
			hasExec = true
			if args := op.GetExec().Meta.Args; len(args) != 1 || args[0] != "/dev/pipes/setup.sh" {
				t.Errorf("expected shebang script to execute via /dev/pipes/setup.sh, got %v", args)
			}
		}
	}
	if !hasExec {
		t.Errorf("expected ExecOp in marshaled LLB")
	}
}

func TestEnvLabelResetAndValidations(t *testing.T) {
	ctx := context.Background()
	s := instructions.NewState(instructions.WithBuildArgs(map[string]string{"FOO": "bar"}))

	err := instructions.ApplyAll(ctx, s,
		instructions.FromScratch(from.Options{As: "base"}),
		instructions.Arg(instructions.ArgDef("FOO")),
		instructions.Env(instructions.Pair("K1", "V1"), instructions.Pair("K2", "$FOO")),
		instructions.UnsetEnv("K1"),
		instructions.Label(instructions.Pair("L1", "1"), instructions.Pair("L2", "2")),
		instructions.UnsetLabel("L1"),
		instructions.Entrypoint("/bin/sh"),
	)
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}

	if v, ok := s.Env(ctx).Get("K2"); !ok || v != "bar" {
		t.Errorf("expected K2=bar, got %q (%v)", v, ok)
	}
	if _, ok := s.Env(ctx).Get("K1"); ok {
		t.Errorf("expected K1 to be unset")
	}
	if _, ok := s.Image.Config.Labels["L1"]; ok {
		t.Errorf("expected L1 to be unset")
	}

	// Inherit with --reset
	child := s.Clone()
	child.Stages = s.Stages
	if err := instructions.From("base", from.Options{
		Reset: []from.ResetKey{from.ResetEnv, from.ResetLabel, from.ResetEntrypoint},
	}).Apply(ctx, child); err != nil {
		t.Fatalf("From with Reset failed: %v", err)
	}
	if len(child.Image.Config.Env) != 0 || len(child.Image.Config.Labels) != 0 || len(child.Image.Config.Entrypoint) != 0 {
		t.Errorf("expected Env, Labels, Entrypoint to be reset, got env=%v labels=%v ep=%v",
			child.Image.Config.Env, child.Image.Config.Labels, child.Image.Config.Entrypoint)
	}

	// Validate Windows STOPSIGNAL rejection
	win := instructions.NewState(instructions.WithPlatform(ocispecs.Platform{OS: "windows", Architecture: "amd64"}))
	if err := instructions.StopSignal("SIGTERM").Apply(ctx, win); err == nil {
		t.Errorf("expected error for STOPSIGNAL on windows")
	}

	// Validate COPY --link with named --chown rejection
	if err := instructions.Copy(dfcopy.Src("a"), dfcopy.Dest("/b"), dfcopy.Options{Link: true, Chown: "alice:staff"}).Apply(ctx, s); err == nil {
		t.Errorf("expected error for COPY --link with named --chown")
	}

	// Validate HEALTHCHECK NONE
	if err := instructions.HealthcheckNone().Apply(ctx, s); err != nil {
		t.Fatalf("HealthcheckNone failed: %v", err)
	}
	if s.Image.Config.Healthcheck == nil || len(s.Image.Config.Healthcheck.Test) != 1 || s.Image.Config.Healthcheck.Test[0] != "NONE" {
		t.Errorf("expected HEALTHCHECK NONE, got %+v", s.Image.Config.Healthcheck)
	}
}

func TestAddGitAndHTTP(t *testing.T) {
	ctx := context.Background()
	s := instructions.NewState()
	if err := instructions.ApplyAll(ctx, s,
		instructions.FromScratch(from.Options{}),
		instructions.Add(add.Src("https://example.com/archive.tar.gz"), add.Dest("/tmp/"), add.Options{
			Checksum: "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
		}),
		instructions.Add(add.Src("https://github.com/moby/buildkit.git#v0.12.0"), add.Dest("/src/buildkit"), add.Options{}),
	); err != nil {
		t.Fatalf("ADD HTTP/Git failed: %v", err)
	}
	var buf bytes.Buffer
	if err := s.Marshal(ctx, &buf); err != nil {
		t.Fatalf("Marshal failed: %v", err)
	}
	if buf.Len() == 0 {
		t.Fatalf("expected non-empty LLB")
	}
	if opts := s.LocalContextOpts(); len(opts) != 0 {
		t.Errorf("expected no local context opts for HTTP/Git ADD, got %d", len(opts))
	}
}

func TestFinalizeParentsLinkAndValidations(t *testing.T) {
	ctx := context.Background()
	s := instructions.NewState(
		instructions.WithLabels(map[string]string{"build": "ci"}),
		instructions.WithHostname("builder-host"),
		instructions.WithShmSize(128*1024*1024),
	)

	err := instructions.ApplyAll(ctx, s,
		instructions.From("alpine:3.20", from.Options{}),
		instructions.Copy(
			dfcopy.Src("pkg/sub/./file.go"),
			dfcopy.Dest("/app/"),
			dfcopy.Options{Parents: true, Link: true, Exclude: []string{"*.tmp"}},
		),
	)
	if err != nil {
		t.Fatalf("ApplyAll failed: %v", err)
	}

	if opts := s.LocalContextOpts(); len(opts) != 1 {
		t.Errorf("expected 1 LocalContextOpts FollowPaths, got %d", len(opts))
	}

	res := s.Finalize()
	if res.Image.Config.Labels["build"] != "ci" {
		t.Errorf("expected Finalize to merge build-level labels")
	}
	if res.SBOM == nil {
		t.Errorf("expected Finalize to populate SBOMTargets")
	}

	if err := instructions.Onbuild("FROM alpine").Apply(ctx, s); err == nil {
		t.Errorf("expected ONBUILD FROM to be rejected")
	}
	if err := instructions.Healthcheck(healthcheck.Options{}).Apply(ctx, s); err == nil {
		t.Errorf("expected empty HEALTHCHECK Test to be rejected")
	}

	// Validate EXPOSE IPv4/IPv6/hostPort/portRange parity with BuildKit convert_expose.go
	if err := instructions.Expose("127.0.0.1:8000-8001:80-81/tcp", "[::1]:8080:8080/udp").Apply(ctx, s); err != nil {
		t.Fatalf("Expose with IP/hostPort/range failed: %v", err)
	}
	for _, p := range []string{"80/tcp", "81/tcp", "8080/udp"} {
		if _, ok := s.Image.Config.ExposedPorts[p]; !ok {
			t.Errorf("expected exposed port %s", p)
		}
	}
	if err := instructions.Expose("8000-8002:80-81/tcp").Apply(ctx, s); err == nil {
		t.Errorf("expected mismatched host/container port range to be rejected")
	}
	if err := instructions.Expose("badip:80:80/tcp").Apply(ctx, s); err == nil {
		t.Errorf("expected invalid IP in EXPOSE to be rejected")
	}

	// Validate symbolic and invalid --chmod via dchapes-mode
	if err := instructions.Copy(dfcopy.Src("a"), dfcopy.Dest("/b"), dfcopy.Options{Chmod: "u+x,g-w"}).Apply(ctx, s); err != nil {
		t.Fatalf("expected valid symbolic chmod to succeed, got: %v", err)
	}
	if err := instructions.Copy(dfcopy.Src("a"), dfcopy.Dest("/b"), dfcopy.Options{Chmod: "9999"}).Apply(ctx, s); err == nil {
		t.Errorf("expected invalid numeric chmod 9999 to be rejected")
	}
	if err := instructions.Copy(dfcopy.Src("a"), dfcopy.Dest("/b"), dfcopy.Options{Chmod: "invalid-mode"}).Apply(ctx, s); err == nil {
		t.Errorf("expected invalid symbolic chmod to be rejected")
	}
}

func TestOnBuildTriggerExecution(t *testing.T) {
	ctx := context.Background()

	// Base stage with typed OnbuildInstr
	base := instructions.NewState()
	if err := instructions.ApplyAll(ctx, base,
		instructions.FromScratch(from.Options{As: "onbuild-base"}),
		instructions.OnbuildInstr("ENV TRIGGERED=yes", instructions.Env(instructions.Pair("TRIGGERED", "yes"))),
	); err != nil {
		t.Fatalf("base stage failed: %v", err)
	}
	if len(base.Image.Config.OnBuild) != 1 {
		t.Fatalf("expected 1 OnBuild entry on base, got %d", len(base.Image.Config.OnBuild))
	}

	// Child stage inheriting from onbuild-base triggers the ONBUILD instruction automatically
	child := base.NewStage()
	if err := instructions.From("onbuild-base", from.Options{As: "child"}).Apply(ctx, child); err != nil {
		t.Fatalf("child From failed: %v", err)
	}
	if v, ok := child.Env(ctx).Get("TRIGGERED"); !ok || v != "yes" {
		t.Errorf("expected ONBUILD trigger to set TRIGGERED=yes, got %q (%v)", v, ok)
	}
	if len(child.Image.Config.OnBuild) != 0 || len(child.OnBuildHooks) != 0 {
		t.Errorf("expected child OnBuild config and hooks to be cleared")
	}

	// Child stage with ResetOnbuild skips the trigger
	resetChild := base.NewStage()
	if err := instructions.From("onbuild-base", from.Options{Reset: []from.ResetKey{from.ResetOnbuild}}).Apply(ctx, resetChild); err != nil {
		t.Fatalf("resetChild From failed: %v", err)
	}
	if _, ok := resetChild.Env(ctx).Get("TRIGGERED"); ok {
		t.Errorf("expected ResetOnbuild to skip ONBUILD trigger")
	}

	// Child stage with BUILDKIT_DISABLE_ONBUILD=true skips the trigger
	disabledChild := base.NewStage()
	disabledChild.BuildArgs = map[string]string{"BUILDKIT_DISABLE_ONBUILD": "true"}
	if err := instructions.From("onbuild-base", from.Options{}).Apply(ctx, disabledChild); err != nil {
		t.Fatalf("disabledChild From failed: %v", err)
	}
	if _, ok := disabledChild.Env(ctx).Get("TRIGGERED"); ok {
		t.Errorf("expected BUILDKIT_DISABLE_ONBUILD=true to skip ONBUILD trigger")
	}

	// External OCI image with Config.OnBuild strings parsed via dockerfile/parser
	extState := instructions.NewState(instructions.WithImageMetaResolver(
		func(ctx context.Context, ref string, platform *ocispecs.Platform) (llb.State, *dockerspec.DockerOCIImage, error) {
			img := &dockerspec.DockerOCIImage{}
			img.OS = "linux"
			img.Architecture = "amd64"
			img.Config.OnBuild = []string{
				"WORKDIR /app",
				"ENV ONBUILD_EXT=1",
				"COPY --chmod=0644 package.json /app/",
				"RUN --mount=type=cache,target=/root/.npm npm install",
				"EXPOSE 3000/tcp",
			}
			return llb.Image(ref), img, nil
		},
	))
	if err := instructions.From("node:22", from.Options{}).Apply(ctx, extState); err != nil {
		t.Fatalf("external OCI OnBuild trigger failed: %v", err)
	}
	if extState.Image.Config.WorkingDir != "/app" {
		t.Errorf("expected ONBUILD WORKDIR /app, got %q", extState.Image.Config.WorkingDir)
	}
	if v, ok := extState.Env(ctx).Get("ONBUILD_EXT"); !ok || v != "1" {
		t.Errorf("expected ONBUILD_EXT=1, got %q (%v)", v, ok)
	}
	if _, ok := extState.Image.Config.ExposedPorts["3000/tcp"]; !ok {
		t.Errorf("expected ONBUILD EXPOSE 3000/tcp")
	}
	if _, ok := extState.CtxPaths["/package.json"]; !ok {
		t.Errorf("expected ONBUILD COPY to track /package.json in CtxPaths")
	}
	if len(extState.Image.Config.OnBuild) != 0 {
		t.Errorf("expected Config.OnBuild to be cleared after triggering, got %v", extState.Image.Config.OnBuild)
	}
}

func TestRunMountsNetworkSecurityDevices(t *testing.T) {
	ctx := context.Background()
	s := instructions.NewState()
	if err := instructions.ApplyAll(ctx, s,
		instructions.FromScratch(from.Options{}),
		instructions.Run(
			run.Exec("/bin/sh", "-c", "echo $MY_SECRET"),
			run.Options{
				Network:  run.NetworkHost,
				Security: run.SecurityInsecure,
				Devices:  []run.Device{{Name: "nvidia.com/gpu=all", Optional: true}},
				Mounts: []run.Mount{
					run.BindMount("/mnt/rw", run.SourcePath("/src"), run.ReadWrite()),
					run.CacheMount("/var/cache/apt", run.UID(1000), run.GID(1000), run.Mode(0750)),
					run.SecretMount("api_key", run.Env("MY_SECRET"), run.Required()),
					run.SSHMount(run.Target("/tmp/ssh.sock"), run.UID(1000), run.Mode(0600)),
				},
			},
		),
	); err != nil {
		t.Fatalf("Run with all mount/network/security/device options failed: %v", err)
	}

	def, err := s.LLB.Marshal(ctx)
	if err != nil {
		t.Fatalf("Marshal failed: %v", err)
	}
	var foundExec bool
	for _, dt := range def.Def {
		var op pb.Op
		if err := op.UnmarshalVT(dt); err == nil && op.GetExec() != nil {
			foundExec = true
			execOp := op.GetExec()
			if execOp.Network != pb.NetMode_HOST {
				t.Errorf("expected NetMode_HOST, got %v", execOp.Network)
			}
			if execOp.Security != pb.SecurityMode_INSECURE {
				t.Errorf("expected SecurityMode_INSECURE, got %v", execOp.Security)
			}
			if len(execOp.CdiDevices) != 1 || execOp.CdiDevices[0].Name != "nvidia.com/gpu=all" || !execOp.CdiDevices[0].Optional {
				t.Errorf("unexpected CDI devices: %+v", execOp.CdiDevices)
			}
		}
	}
	if !foundExec {
		t.Fatalf("expected ExecOp in marshaled LLB")
	}
}

func TestWithConstraintsAndLocation(t *testing.T) {
	ctx := context.Background()
	sm := llb.NewSourceMap(nil, "Dockerfile", "dockerfile", []byte("FROM alpine:latest\nWORKDIR /app\nRUN echo hi\n"))

	s, err := instructions.BuildStage(ctx, []instructions.Instruction{
		instructions.WithLocation(instructions.From("alpine:latest", from.Options{}), sm, parser.Range{
			Start: parser.Position{Line: 1, Character: 0},
			End:   parser.Position{Line: 1, Character: 18},
		}),
		instructions.WithLocation(instructions.Workdir("/app"), sm, parser.Range{
			Start: parser.Position{Line: 2, Character: 0},
			End:   parser.Position{Line: 2, Character: 12},
		}),
		instructions.WithConstraints(instructions.Run(run.Shell("echo hi"), run.Options{}), llb.WithCustomName("custom-run")),
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(s.Constraints) != 0 {
		t.Fatalf("expected s.Constraints to be restored, got %d", len(s.Constraints))
	}

	def, err := s.LLB.Marshal(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if def.Source == nil || len(def.Source.Locations) == 0 {
		t.Fatalf("expected source locations on marshaled LLB definition, got %+v", def.Source)
	}
}

package instructions

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"maps"
	"math"
	"slices"
	"strings"
	"time"

	"github.com/containerd/platforms"
	"github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/frontend/dockerfile/shell"
	"github.com/moby/buildkit/solver/pb"
	"github.com/moby/buildkit/util/apicaps"
	dockerspec "github.com/moby/docker-image-spec/specs-go/v1"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
)

const historyComment = "buildkit.dockerfile.v0"

// ArgValue records a build argument declared in a stage.
type ArgValue struct {
	Key   string
	Value *string
}

// ValueString returns the argument's value or empty string if unset.
func (a ArgValue) ValueString() string {
	if a.Value == nil {
		return ""
	}
	return *a.Value
}

// SecretInfo records a secret ID referenced by a RUN instruction.
type SecretInfo struct {
	Required bool
}

// SSHInfo records an SSH socket ID referenced by a RUN instruction.
type SSHInfo struct {
	Required bool
}

// ContextResolver resolves a named build context (or external stage) into an
// LLB state and optional OCI image config.
type ContextResolver func(ctx context.Context, name string) (llb.State, *dockerspec.DockerOCIImage, error)

// ImageMetaResolver resolves an external image reference into an LLB state
// and OCI image config (e.g. via BuildKit's llb.ImageMetaResolver).
type ImageMetaResolver func(ctx context.Context, ref string, platform *ocispecs.Platform) (llb.State, *dockerspec.DockerOCIImage, error)

// State holds the mutable build state passed to each Instruction callback.
type State struct {
	LLB       llb.State
	Image     *dockerspec.DockerOCIImage
	BaseImage *dockerspec.DockerOCIImage

	Platform       ocispecs.Platform
	TargetPlatform ocispecs.Platform
	BuildPlatform  ocispecs.Platform

	BuildContext  llb.State
	NamedContexts map[string]llb.State
	Stages        map[string]*State
	StageName     string

	BuildArgs  map[string]string
	GlobalArgs *llb.EnvList
	StageArgs  []ArgValue

	ProxyEnv         *llb.ProxyEnv
	LLBCaps          *apicaps.CapSet
	IgnoreCache      bool
	Epoch            *time.Time
	CacheIDNamespace string

	Ulimits        []*pb.Ulimit
	Devices        []*pb.CDIDevice
	ExtraHosts     []llb.HostIP
	ShmSize        int64
	CgroupParent   string
	LinuxResources *pb.LinuxResources

	CtxPaths map[string]struct{}
	Paths    map[string]struct{}
	Secrets  map[string]SecretInfo
	SSH      map[string]SSHInfo

	PrefixPlatform bool
	CmdIndex       int
	CmdTotal       int
	WorkdirSet     bool
	CmdSet         bool
	EntrypointSet  bool
	HealthcheckSet bool

	GitAdvice        bool
	GitDebugCommands bool

	ShellLex *shell.Lex

	ContextResolver   ContextResolver
	ImageMetaResolver ImageMetaResolver

	// Writer receives human-readable history/trace lines when non-nil.
	Writer io.Writer
}

// StateOption configures a new State.
type StateOption func(*State)

// WithBuildContext sets the main build context LLB state.
func WithBuildContext(st llb.State) StateOption {
	return func(s *State) { s.BuildContext = st }
}

// WithPlatform sets the target and current platform.
func WithPlatform(p ocispecs.Platform) StateOption {
	return func(s *State) {
		p = platforms.Normalize(p)
		s.Platform = p
		s.TargetPlatform = p
	}
}

// WithBuildPlatform sets the build platform.
func WithBuildPlatform(p ocispecs.Platform) StateOption {
	return func(s *State) { s.BuildPlatform = platforms.Normalize(p) }
}

// WithBuildArgs sets user-supplied --build-arg values.
func WithBuildArgs(args map[string]string) StateOption {
	return func(s *State) {
		s.BuildArgs = maps.Clone(args)
		s.ProxyEnv = proxyEnvFromBuildArgs(args)
	}
}

// WithLLBCaps sets the BuildKit LLB capability set.
func WithLLBCaps(caps *apicaps.CapSet) StateOption {
	return func(s *State) { s.LLBCaps = caps }
}

// WithEpoch sets SOURCE_DATE_EPOCH for reproducible image timestamps.
func WithEpoch(t *time.Time) StateOption {
	return func(s *State) { s.Epoch = t }
}

// WithCacheIDNamespace sets the namespace prefix for cache mounts.
func WithCacheIDNamespace(ns string) StateOption {
	return func(s *State) { s.CacheIDNamespace = ns }
}

// WithIgnoreCache disables caching for subsequent operations.
func WithIgnoreCache(ignore bool) StateOption {
	return func(s *State) { s.IgnoreCache = ignore }
}

// WithWriter sets an io.Writer to receive applied instruction descriptions.
func WithWriter(w io.Writer) StateOption {
	return func(s *State) { s.Writer = w }
}

// WithContextResolver sets a custom resolver for named build contexts.
func WithContextResolver(r ContextResolver) StateOption {
	return func(s *State) { s.ContextResolver = r }
}

// WithImageMetaResolver sets a custom resolver for base image metadata.
func WithImageMetaResolver(r ImageMetaResolver) StateOption {
	return func(s *State) { s.ImageMetaResolver = r }
}

// NewState creates an initialized State with sensible defaults.
func NewState(opts ...StateOption) *State {
	defPlat := platforms.Normalize(platforms.DefaultSpec())
	s := &State{
		LLB:            llb.Scratch(),
		Image:          newEmptyImage(defPlat),
		Platform:       defPlat,
		TargetPlatform: defPlat,
		BuildPlatform:  defPlat,
		BuildContext:   llb.Local("context"),
		NamedContexts:  make(map[string]llb.State),
		Stages:         make(map[string]*State),
		BuildArgs:      make(map[string]string),
		GlobalArgs:     &llb.EnvList{},
		CtxPaths:       make(map[string]struct{}),
		Paths:          make(map[string]struct{}),
		Secrets:        make(map[string]SecretInfo),
		SSH:            make(map[string]SSHInfo),
		ShellLex:       shell.NewLex('\\'),
	}
	for _, opt := range opts {
		if opt != nil {
			opt(s)
		}
	}
	return s
}

func newEmptyImage(p ocispecs.Platform) *dockerspec.DockerOCIImage {
	img := &dockerspec.DockerOCIImage{}
	img.OS = p.OS
	img.Architecture = p.Architecture
	img.Variant = p.Variant
	img.RootFS.Type = "layers"
	return img
}

// Clone returns an independent copy of State, sharing immutable/registry maps
// appropriately for stage inheritance.
func (s *State) Clone() *State {
	c := *s
	c.Image = cloneDockerImage(s.Image)
	if s.BaseImage != nil {
		c.BaseImage = cloneDockerImage(s.BaseImage)
	}
	c.BuildArgs = maps.Clone(s.BuildArgs)
	c.StageArgs = slices.Clone(s.StageArgs)
	c.CtxPaths = make(map[string]struct{})
	c.Paths = maps.Clone(s.Paths)
	c.Secrets = maps.Clone(s.Secrets)
	c.SSH = maps.Clone(s.SSH)
	if s.ShellLex != nil {
		lex := *s.ShellLex
		c.ShellLex = &lex
	}
	return &c
}

func cloneDockerImage(src *dockerspec.DockerOCIImage) *dockerspec.DockerOCIImage {
	if src == nil {
		return nil
	}
	cp := *src
	cp.Config.Env = slices.Clone(src.Config.Env)
	cp.Config.Cmd = slices.Clone(src.Config.Cmd)
	cp.Config.Entrypoint = slices.Clone(src.Config.Entrypoint)
	cp.Config.Shell = slices.Clone(src.Config.Shell)
	cp.Config.OnBuild = slices.Clone(src.Config.OnBuild)
	cp.Config.Labels = maps.Clone(src.Config.Labels)
	cp.Config.ExposedPorts = maps.Clone(src.Config.ExposedPorts)
	cp.Config.Volumes = maps.Clone(src.Config.Volumes)
	if src.Config.Healthcheck != nil {
		hc := *src.Config.Healthcheck
		hc.Test = slices.Clone(src.Config.Healthcheck.Test)
		cp.Config.Healthcheck = &hc
	}
	cp.History = slices.Clone(src.History)
	cp.RootFS.DiffIDs = slices.Clone(src.RootFS.DiffIDs)
	return &cp
}

// AddStage registers a named stage in the state's stage registry.
func (s *State) AddStage(name string, st *State) {
	if name == "" || st == nil {
		return
	}
	if s.Stages == nil {
		s.Stages = make(map[string]*State)
	}
	s.Stages[strings.ToLower(name)] = st
}

// Stage looks up a previously registered stage by name (case-insensitive).
func (s *State) Stage(name string) (*State, bool) {
	if s.Stages == nil {
		return nil, false
	}
	st, ok := s.Stages[strings.ToLower(name)]
	return st, ok
}

// Env returns the current LLB environment variables as a shell.EnvGetter.
func (s *State) Env(ctx context.Context) shell.EnvGetter {
	env, err := s.LLB.Env(ctx)
	if err != nil {
		return &llb.EnvList{}
	}
	return env
}

// Expand expands environment/build-arg references in word using ShellLex.
func (s *State) Expand(ctx context.Context, word string) (string, error) {
	if s.ShellLex == nil {
		return word, nil
	}
	newword, _, err := s.ShellLex.ProcessWord(word, s.Env(ctx))
	return newword, err
}

// ExpandWords expands a word into multiple words using ShellLex.
func (s *State) ExpandWords(ctx context.Context, word string) ([]string, error) {
	if s.ShellLex == nil {
		return []string{word}, nil
	}
	words, err := s.ShellLex.ProcessWords(word, s.Env(ctx))
	return words, err
}

// ExpandRaw expands variables while preserving quotes and escapes.
func (s *State) ExpandRaw(ctx context.Context, word string) (string, error) {
	lex := shell.NewLex('\\')
	lex.SkipProcessQuotes = true
	newword, _, err := lex.ProcessWord(word, s.Env(ctx))
	return newword, err
}

// CommitHistory appends an OCI history entry and writes to s.Writer if set.
func (s *State) CommitHistory(msg string, withLayer bool) {
	if withLayer {
		msg += " # buildkit"
	}
	s.Image.History = append(s.Image.History, ocispecs.History{
		CreatedBy:  msg,
		Comment:    historyComment,
		EmptyLayer: !withLayer,
		Created:    s.Epoch,
	})
	if s.Writer != nil {
		_, _ = fmt.Fprintln(s.Writer, msg)
	}
}

// Marshal marshals the current LLB state and writes the protobuf definition to w.
func (s *State) Marshal(ctx context.Context, w io.Writer, opts ...llb.ConstraintsOpt) error {
	def, err := s.LLB.Marshal(ctx, opts...)
	if err != nil {
		return err
	}
	return llb.WriteTo(def, w)
}

// WriteImageConfig writes the OCI image configuration as JSON to w.
func (s *State) WriteImageConfig(w io.Writer) error {
	enc := json.NewEncoder(w)
	enc.SetIndent("", "  ")
	return enc.Encode(s.Image)
}

// dfCmd attaches the com.docker.dockerfile.v1.command LLB description.
func dfCmd(cmd string) llb.ConstraintsOpt {
	return llb.WithDescription(map[string]string{
		"com.docker.dockerfile.v1.command": cmd,
	})
}

func (s *State) prefixCommand(str string) string {
	if s.CmdTotal == 0 {
		return str
	}
	out := "["
	if s.PrefixPlatform {
		out += platforms.FormatAll(s.Platform) + " "
	}
	if s.StageName != "" {
		out += s.StageName + " "
	}
	s.CmdIndex++
	out += fmt.Sprintf("%*d/%d] ", int(1+math.Log10(float64(s.CmdTotal))), s.CmdIndex, s.CmdTotal)
	return out + str
}

func defaultShell(osName string) []string {
	if osName == "windows" {
		return []string{"cmd", "/S", "/C"}
	}
	return []string{"/bin/sh", "-c"}
}

func withShell(img *dockerspec.DockerOCIImage, args []string) []string {
	var sh []string
	if len(img.Config.Shell) > 0 {
		sh = slices.Clone(img.Config.Shell)
	} else {
		sh = defaultShell(img.OS)
	}
	return append(sh, strings.Join(args, " "))
}

func addEnvSlice(env []string, k, v string) []string {
	for i, envVar := range env {
		key, _ := parseKeyValue(envVar)
		if shell.EqualEnvKeys(key, k) {
			env[i] = k + "=" + v
			return env
		}
	}
	return append(env, k+"="+v)
}

func delEnvSlice(env []string, k string) []string {
	return slices.DeleteFunc(env, func(envVar string) bool {
		key, _ := parseKeyValue(envVar)
		return shell.EqualEnvKeys(key, k)
	})
}

func parseKeyValue(env string) (string, string) {
	parts := strings.SplitN(env, "=", 2)
	if len(parts) > 1 {
		return parts[0], parts[1]
	}
	return parts[0], ""
}

func proxyEnvFromBuildArgs(args map[string]string) *llb.ProxyEnv {
	pe := &llb.ProxyEnv{}
	isNil := true
	keys := slices.Collect(maps.Keys(args))
	slices.Sort(keys)
	for _, k := range keys {
		v := args[k]
		switch {
		case strings.EqualFold(k, "http_proxy"):
			pe.HTTPProxy = v
			isNil = false
		case strings.EqualFold(k, "https_proxy"):
			pe.HTTPSProxy = v
			isNil = false
		case strings.EqualFold(k, "ftp_proxy"):
			pe.FTPProxy = v
			isNil = false
		case strings.EqualFold(k, "no_proxy"):
			pe.NoProxy = v
			isNil = false
		case strings.EqualFold(k, "all_proxy"):
			pe.AllProxy = v
			isNil = false
		}
	}
	if isNil {
		return nil
	}
	return pe
}

// Package lumet plugs github.com/ep0ll/lumet/instructions into the solver.
//
// It lives in its own package so that solver itself has no dependency on
// lumet. Usage:
//
//	s, _ := solver.New(client, solver.WithFrontend(lumet.Factory(stage)))
//	res, err := s.Solve(ctx)
package lumet

import (
	"context"
	"encoding/json"
	"strings"

	"github.com/containerd/platforms"
	"github.com/distribution/reference"
	"github.com/ep0ll/lumet/frontend"
	"github.com/ep0ll/lumet/gateway"
	"github.com/ep0ll/lumet/instructions"
	"github.com/ep0ll/lumet/instructions/subrequests"
	"github.com/ep0ll/lumet/sbom"
	"github.com/ep0ll/lumet/solver"
	"github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/client/llb/sourceresolver"
	gwclient "github.com/moby/buildkit/frontend/gateway/client"
	"github.com/moby/buildkit/frontend/subrequests/outline"
	"github.com/moby/buildkit/frontend/subrequests/targets"
	dockerspec "github.com/moby/docker-image-spec/specs-go/v1"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
	"github.com/pkg/errors"
)

// Env is handed to a StageFunc once per target platform.
type Env struct {
	Client   frontend.Client
	Platform ocispecs.Platform
	Index    int
	// StateOptions carries platform, build args, LLB caps, gateway client and
	// an image meta resolver. Pass it to instructions.BuildStage/NewState.
	StateOptions []instructions.StateOption
}

// StageFunc builds and returns the FINAL stage state for env.Platform.
// Earlier stages are built inside it and referenced with From/Copy --from.
type StageFunc func(ctx context.Context, env *Env) (*instructions.State, error)

// Factory returns a solver.FrontendFactory that drives fn.
func Factory(fn StageFunc) solver.FrontendFactory {
	return func(_ context.Context, s *solver.Solver) (solver.Frontend, error) {
		return New(s.Client(), fn), nil
	}
}

type Frontend struct {
	c     frontend.Client
	stage StageFunc
}

func New(c frontend.Client, fn StageFunc) *Frontend { return &Frontend{c: c, stage: fn} }

var (
	_ solver.Frontend = (*Frontend)(nil)
	_ solver.Compiler = (*Frontend)(nil)
)

func (f *Frontend) Handle(ctx context.Context) (*gwclient.Result, error) {
	gw := gateway.New(f.c.BuildOpts().Opts)
	res, _, err := gw.HandleRequest(ctx, nil, gateway.RequestHandler{
		Outline: func(ctx context.Context) (*outline.Outline, error) {
			s, err := f.build(ctx, nil, 0)
			if err != nil {
				return nil, err
			}
			return subrequests.Outline(s), nil
		},
		ListTargets: func(ctx context.Context) (*targets.List, error) {
			s, err := f.build(ctx, nil, 0)
			if err != nil {
				return nil, err
			}
			return subrequests.ListTargets(s), nil
		},
		Build: func(ctx context.Context) (*gwclient.Result, error) {
			return solver.Build(ctx, f.c, f, nil)
		},
	})
	return res, err
}

// Compile implements solver.Compiler.
func (f *Frontend) Compile(ctx context.Context, p *ocispecs.Platform, idx int) (*solver.Compiled, error) {
	s, err := f.build(ctx, p, idx)
	if err != nil {
		return nil, err
	}
	if err := s.ResolveSourceDateEpoch(ctx); err != nil {
		return nil, err
	}
	r := s.Finalize()
	return &solver.Compiled{
		State:     r.LLB,
		Image:     r.Image,
		BaseImage: r.BaseImage,
		SBOM: &sbom.SBOMTargets{
			Core:        r.SBOM.Core,
			Extras:      r.SBOM.Extras,
			IgnoreCache: r.IgnoreCache,
		},
	}, nil
}

func (f *Frontend) build(ctx context.Context, p *ocispecs.Platform, idx int) (*instructions.State, error) {
	s, err := f.stage(ctx, f.newEnv(p, idx))
	if err != nil {
		return nil, err
	}
	if s == nil {
		return nil, errors.New("lumet: StageFunc returned a nil state")
	}
	return s, nil
}

func (f *Frontend) newEnv(p *ocispecs.Platform, idx int) *Env {
	bo := f.c.BuildOpts()

	target := platforms.DefaultSpec()
	if p != nil {
		target = *p
	}
	buildArgs := map[string]string{}
	for k, v := range bo.Opts {
		if name, ok := strings.CutPrefix(k, "build-arg:"); ok {
			buildArgs[name] = v
		}
	}
	caps := bo.LLBCaps

	return &Env{
		Client:   f.c,
		Platform: platforms.Normalize(target),
		Index:    idx,
		StateOptions: []instructions.StateOption{
			instructions.WithPlatform(target),
			instructions.WithBuildPlatform(platforms.DefaultSpec()),
			instructions.WithBuildArgs(buildArgs),
			instructions.WithLLBCaps(&caps),
			instructions.WithGatewayClient(f.c),
			instructions.WithImageMetaResolver(imageMetaResolver(f.c, bo.Opts["image-resolve-mode"])),
		},
	}
}

// imageMetaResolver resolves base images (and their config, incl. ONBUILD)
// through the BuildKit gateway, pinning the result by digest.
func imageMetaResolver(r llb.ImageMetaResolver, mode string) instructions.ImageMetaResolver {
	return func(ctx context.Context, ref string, p *ocispecs.Platform) (llb.State, *dockerspec.DockerOCIImage, error) {
		named, err := reference.ParseNormalizedNamed(ref)
		if err != nil {
			return llb.State{}, nil, errors.Wrapf(err, "invalid image reference %q", ref)
		}
		ref = reference.TagNameOnly(named).String()

		_, dgst, dt, err := r.ResolveImageConfig(ctx, ref, sourceresolver.Opt{
			ImageOpt: &sourceresolver.ResolveImageOpt{
				ResolveMode: mode,
				Platform:    p,
			},
		})
		if err != nil {
			return llb.State{}, nil, err
		}
		var img dockerspec.DockerOCIImage
		if err := json.Unmarshal(dt, &img); err != nil {
			return llb.State{}, nil, errors.Wrapf(err, "parsing image config for %q", ref)
		}

		pinned := ref
		if _, ok := named.(reference.Digested); !ok {
			pinned = ref + "@" + dgst.String()
		}
		opts := []llb.ImageOption{llb.WithMetaResolver(r)}
		if p != nil {
			opts = append(opts, llb.Platform(*p))
		}
		return llb.Image(pinned, opts...), &img, nil
	}
}

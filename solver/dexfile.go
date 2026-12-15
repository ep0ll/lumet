package solver

import (
	"context"

	"github.com/dexnore/dexfile"
	"github.com/dexnore/dexfile/context/buildcontext"
	"github.com/dexnore/dexfile/dex2llb"
	"github.com/dexnore/dexfile/gateway"
	"github.com/dexnore/dexfile/instructions/parser"
	"github.com/moby/buildkit/frontend/dockerfile/linter"
	gwclient "github.com/moby/buildkit/frontend/gateway/client"
	"github.com/moby/buildkit/frontend/subrequests/lint"
	"github.com/moby/buildkit/frontend/subrequests/outline"
	"github.com/moby/buildkit/frontend/subrequests/targets"
	"github.com/moby/buildkit/solver/pb"
	"github.com/moby/buildkit/util/apicaps"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
	"github.com/pkg/errors"
)

var _ = buildcontext.KeyFilename

// DexfileFrontend is the default FrontendFactory: it loads a Dexfile from the
// build context and compiles it with dex2llb.
func DexfileFrontend(ctx context.Context, s *Solver) (Frontend, error) {
	bClient, err := s.BuildClient()
	if err != nil {
		return nil, err
	}
	src, err := bClient.Dexfile(ctx)
	if err != nil {
		return nil, err
	}
	return &dexfileFrontend{s: s, bClient: bClient, src: src}, nil
}

type dexfileFrontend struct {
	s       *Solver
	bClient dexfile.BuildClient
	src     dexfile.Source
}

func (f *dexfileFrontend) Handle(ctx context.Context) (*gwclient.Result, error) {
	client, src := f.s.client, f.src

	convertOpt := dexfile.ConvertOpt{
		Config:       client.Config(),
		Client:       client,
		BC:           f.bClient,
		SourceMap:    src.Sources(),
		MetaResolver: client,
		Solver:       f.s,
		LLBCaps:      new(apicaps.CapSet),
		Warn: func(rulename, description, url, msg string, location []parser.Range) {
			startLine := 0
			if len(location) > 0 {
				startLine = location[0].Start.Line
			}
			msg = linter.LintFormatShort(rulename, msg, startLine)
			src.WarnSources(ctx, msg, warnOpts(location, [][]byte{[]byte(description)}, url))
		},
	}
	*convertOpt.LLBCaps = client.LLBCaps()

	bc, err := f.bClient.BuildContext(ctx)
	if err != nil {
		return nil, errors.Wrap(err, "failed to create build context")
	}
	d2l, err := dex2llb.New()
	if err != nil {
		return nil, err
	}

	comp := &dexCompiler{d2l: d2l, data: src.Sources().Data, opt: convertOpt}

	res, ok, err := gateway.New(client, bc).HandleRequest(ctx, src, gateway.RequestHandler{
		ExternalFrontend: func(ctx context.Context, ref string) (*gwclient.Result, error) {
			return ForwardGateway(ctx, client, ref)
		},
		Outline: func(ctx context.Context) (*outline.Outline, error) {
			return d2l.Outline(ctx, src.Sources().Data, convertOpt)
		},
		ListTargets: func(ctx context.Context) (*targets.List, error) {
			return d2l.ListTargets(ctx, src.Sources().Data)
		},
		Lint: func(ctx context.Context) (*lint.LintResults, error) {
			return d2l.Lint(ctx, src.Sources().Data, convertOpt)
		},
		Dexfile: func(ctx context.Context) (*gwclient.Result, error) {
			return Build(ctx, client, comp, src.Sources())
		},
	})
	// Preserve HandleRequest semantics: a handled request wins over err.
	if ok {
		return res, nil
	}
	return res, err
}

// dexCompiler adapts dex2llb to the Compiler interface.
type dexCompiler struct {
	d2l  dexfile.Dexfile2LLB
	data []byte
	opt  dexfile.ConvertOpt
}

func (d *dexCompiler) Compile(ctx context.Context, platform *ocispecs.Platform, idx int) (*Compiled, error) {
	opt := d.opt // value copy: safe to tweak per platform
	opt.TargetPlatform = platform
	if idx != 0 {
		opt.Warn = nil // only the primary platform reports lint warnings
	}
	// NOTE: adjust the dereference/address-of below to match dex2llb's
	// actual return types (st: *llb.State vs llb.State, img: value vs pointer).
	st, img, baseImg, scan, err := d.d2l.Compile(ctx, d.data, opt)
	if err != nil {
		return nil, err
	}
	return &Compiled{State: *st, Image: &img, BaseImage: baseImg, SBOM: scan}, nil
}

func warnOpts(r []parser.Range, detail [][]byte, url string) gwclient.WarnOpts {
	opts := gwclient.WarnOpts{Level: 1, Detail: detail, URL: url}
	if r == nil {
		return opts
	}
	opts.Range = make([]*pb.Range, 0, len(r))
	for _, x := range r {
		opts.Range = append(opts.Range, &pb.Range{
			Start: &pb.Position{Line: int32(x.Start.Line), Character: int32(x.Start.Character)},
			End:   &pb.Position{Line: int32(x.End.Line), Character: int32(x.End.Character)},
		})
	}
	return opts
}

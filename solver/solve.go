package solver

import (
	"context"
	"sync"

	"github.com/dexnore/dexfile"
	buildClient "github.com/dexnore/dexfile/context"
	"github.com/dexnore/dexfile/context/buildcontext"
	gwclient "github.com/moby/buildkit/frontend/gateway/client"
	"github.com/pkg/errors"
)

// Solver drives a build through a pluggable Frontend. By default it uses the
// Dexfile text frontend; use WithFrontend to plug in e.g. the lumet
// instructions frontend (see package solver/lumet).
type Solver struct {
	client  dexfile.Client
	factory FrontendFactory

	// The build client reads/resolves a Dexfile from the build context, which
	// programmatic frontends do not need, so it is created lazily.
	bOnce   sync.Once
	bClient dexfile.BuildClient
	bErr    error
}

// Option configures a Solver.
type Option func(*Solver)

// WithFrontend overrides the frontend (default: DexfileFrontend).
func WithFrontend(f FrontendFactory) Option {
	return func(s *Solver) {
		if f != nil {
			s.factory = f
		}
	}
}

func New(client dexfile.Client, opts ...Option) (*Solver, error) {
	if client == nil {
		return nil, errors.New("solver: client is nil")
	}
	s := &Solver{client: client, factory: DexfileFrontend}
	for _, o := range opts {
		o(s)
	}
	return s, nil
}

func (s *Solver) Client() dexfile.Client { return s.client }

// BuildClient returns the Dexfile build client, creating it on first use.
func (s *Solver) BuildClient() (dexfile.BuildClient, error) {
	s.bOnce.Do(func() { s.bClient, s.bErr = buildClient.New(s.client) })
	return s.bClient, s.bErr
}

func (s *Solver) Solve(ctx context.Context) (*gwclient.Result, error) {
	f, err := s.factory(ctx, s)
	if err != nil {
		return nil, err
	}
	return f.Handle(ctx)
}

// With returns a Solver for a nested build (BUILD/IMPORT). The frontend is
// inherited, so nested builds stay on the same frontend.
func (s *Solver) With(client dexfile.Client, bc dexfile.BuildContext) (dexfile.Solver, error) {
	if client == nil {
		c := s.client.Clone()
		c.DelOpt("cmdline", "source", "build-arg:BUILDKIT_SYNTAX")
		c.SetOpt(buildcontext.KeyFilename, bc.Filename)
		client = c
	}
	return New(client, WithFrontend(s.factory))
}

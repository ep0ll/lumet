package gateway

import (
	"context"
	"fmt"

	"github.com/dexnore/dexfile"
	"github.com/moby/buildkit/client/llb/sourceresolver"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
)

// dexnoreRevisionKey is the image config label that stamps a frontend image
// with the dexfile revision it was built from.
const dexnoreRevisionKey = "io.dexnore.dexfile.revision"

// ForDexfile returns a Gateway wired for the Dexfile frontend. This is the
// only place that knows about dexfile; the rest of the package works for any
// BuildKit frontend.
func ForDexfile(c dexfile.Client, options ...Option) Gateway {
	defaults := []Option{
		WithImageConfigResolver(dexfileResolver(c)),
		WithSelfMatcher(isDexfileSelf),
	}
	return New(c.BuildOpts().Opts, append(defaults, options...)...)
}

func dexfileResolver(c dexfile.Client) ImageConfigResolverFunc {
	return func(ctx context.Context, ref string) ([]byte, error) {
		_, _, cfg, err := c.ResolveImageConfig(ctx, ref, sourceresolver.Opt{
			LogName: fmt.Sprintf("detecting %s: is external frontend?", ref),
			ImageOpt: &sourceresolver.ResolveImageOpt{
				ResolveMode: c.Config().ImageResolveMode.String(),
			},
		})
		return cfg, err
	}
}

func isDexfileSelf(cfg ocispecs.Image) bool {
	return cfg.Config.Labels[dexnoreRevisionKey] == dexfile.Version
}

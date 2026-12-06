package instructions

import (
	"context"
	"fmt"
	"slices"

	"github.com/ep0ll/lumet/instructions/healthcheck"
	dockerspec "github.com/moby/docker-image-spec/specs-go/v1"
)

// Healthcheck configures container health checking in the OCI image config
// (Dockerfile HEALTHCHECK).
func Healthcheck(opts healthcheck.Options) Instruction {
	return InstructionFunc(func(ctx context.Context, s *State) error {
		s.HealthcheckSet = true
		s.Image.Config.Healthcheck = &dockerspec.HealthcheckConfig{
			Test:          slices.Clone(opts.Test.Args),
			Interval:      opts.Interval,
			Timeout:       opts.Timeout,
			StartPeriod:   opts.StartPeriod,
			StartInterval: opts.StartInterval,
			Retries:       opts.Retries,
		}
		s.CommitHistory(fmt.Sprintf("HEALTHCHECK %+v", *s.Image.Config.Healthcheck), false)
		return nil
	})
}

// HealthcheckNone disables any healthcheck inherited from the base image
// (Dockerfile HEALTHCHECK NONE).
func HealthcheckNone() Instruction {
	return Healthcheck(healthcheck.Options{Test: healthcheck.None()})
}

package instructions

import "context"

// Onbuild records a trigger instruction expression in the OCI image config
// to be executed when this image is used as the base for a downstream build
// (Dockerfile ONBUILD).
func Onbuild(expr string) Instruction {
	return InstructionFunc(func(ctx context.Context, s *State) error {
		s.Image.Config.OnBuild = append(s.Image.Config.OnBuild, expr)
		return nil
	})
}

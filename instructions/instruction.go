// Package instructions provides a decoupled, idiomatic Go API for BuildKit
// Dockerfile instructions. Every instruction is a Go function returning a
// callback implementing the Instruction interface, which mutates a State to
// produce LLB operations, LLB descriptions, OCI image config, and image history.
package instructions

import (
	"context"
)

// Instruction applies a single build step to a State, updating its LLB state,
// LLB metadata/descriptions, OCI image config, and image history.
type Instruction interface {
	Apply(ctx context.Context, s *State) error
}

// InstructionFunc is a function type that implements Instruction.
type InstructionFunc func(ctx context.Context, s *State) error

// Apply invokes f(ctx, s).
func (f InstructionFunc) Apply(ctx context.Context, s *State) error {
	return f(ctx, s)
}

// ApplyAll applies a sequence of instructions to s in order, stopping at the
// first error.
func ApplyAll(ctx context.Context, s *State, instrs ...Instruction) error {
	for _, instr := range instrs {
		if instr == nil {
			continue
		}
		if err := instr.Apply(ctx, s); err != nil {
			return err
		}
	}
	return nil
}

// BuildStage creates a new State using opts, applies all instructions in order,
// and returns the resulting State.
func BuildStage(ctx context.Context, instrs []Instruction, opts ...StateOption) (*State, error) {
	s := NewState(opts...)
	s.CmdTotal = len(instrs)
	if err := ApplyAll(ctx, s, instrs...); err != nil {
		return nil, err
	}
	return s, nil
}

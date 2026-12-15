package instructions

import (
	"context"

	"github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/solver/pb"
)

type instructionConstraintsKey struct{}

// WithConstraints applies BuildKit constraints to every LLB vertex emitted by
// instr and by instructions nested beneath it. Nested scopes accumulate in
// outer-to-inner order. It accepts any llb.ConstraintsOpt, including options
// returned by a language-specific source mapper.
//
// Graph-producing constructors such as Copy, Add, Run, From, and Workdir
// also accept trailing ...llb.ConstraintsOpt arguments. Constructor options
// annotate that instruction's primary LLB vertex; use this wrapper when you
// intentionally want the same constraints on every vertex in a composite
// instruction and its descendants.
//
// Constraints can only annotate vertices that an instruction actually emits.
// Metadata-only instructions such as USER, ENV, ARG, CMD, ENTRYPOINT, LABEL,
// EXPOSE, SHELL, and HEALTHCHECK update stage/image configuration but do not
// create solver vertices; like BuildKit's Dockerfile frontend, Lumet does not
// synthesize no-op vertices solely to give those instructions source locations.
//
// A custom InstructionFunc can apply inherited constraints by passing
// LLBConstraints(ctx, localOptions...) to the LLB operation it creates.
func WithConstraints(instr Instruction, opts ...llb.ConstraintsOpt) Instruction {
	if instr == nil {
		return nil
	}

	return InstructionFunc(func(ctx context.Context, s *State) error {
		if ctx == nil {
			ctx = context.Background()
		}

		scoped := LLBConstraints(ctx, opts...)
		return instr.Apply(context.WithValue(ctx, instructionConstraintsKey{}, scoped), s)
	})
}

// WithSourceLocation annotates every LLB vertex emitted by instr and its
// nested instructions with a BuildKit source-map location. For a single graph
// instruction, pass source.Location(ranges) as a trailing option to Copy,
// Add, Run, From, or Workdir to annotate only that instruction's primary
// vertex. source is normally created with llb.NewSourceMap; ranges identify
// spans in source.Data. Use multiple ranges for non-contiguous syntax regions.
func WithSourceLocation(instr Instruction, source *llb.SourceMap, ranges ...*pb.Range) Instruction {
	if source == nil {
		return instr
	}
	return WithConstraints(instr, source.Location(ranges))
}

// LLBConstraints returns the constraints active for the current instruction
// scope followed by opts. Use it from custom InstructionFunc implementations
// when creating LLB vertices. LLB APIs that accept ...llb.ConstraintsOpt can
// receive the returned slice directly. For APIs with a narrower option type
// (such as ...llb.RunOption), append each returned option to that option slice.
// The returned slice is independent of the context value and can be extended.
func LLBConstraints(ctx context.Context, opts ...llb.ConstraintsOpt) []llb.ConstraintsOpt {
	var active []llb.ConstraintsOpt
	if ctx != nil {
		if scoped, ok := ctx.Value(instructionConstraintsKey{}).([]llb.ConstraintsOpt); ok {
			active = scoped
		}
	}

	out := make([]llb.ConstraintsOpt, 0, len(active)+len(opts))
	out = append(out, active...)
	out = append(out, opts...)
	return out
}

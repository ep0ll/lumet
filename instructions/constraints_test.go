package instructions

import (
	"context"
	"testing"

	dfadd "github.com/ep0ll/lumet/instructions/add"
	dfcopy "github.com/ep0ll/lumet/instructions/copy"
	dffrom "github.com/ep0ll/lumet/instructions/from"
	runopts "github.com/ep0ll/lumet/instructions/run"
	"github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/solver/pb"
	digest "github.com/opencontainers/go-digest"
)

func TestWithSourceLocationScopesAccumulate(t *testing.T) {
	parent := llb.NewSourceMap(nil, "parent.lang", "custom", []byte("line one\nparent"))
	child := llb.NewSourceMap(nil, "child.lang", "custom", []byte("line one\nchild"))

	var got []*llb.SourceLocation
	leaf := InstructionFunc(func(ctx context.Context, _ *State) error {
		got = llb.NewConstraints(LLBConstraints(ctx)...).SourceLocations
		return nil
	})
	nested := WithSourceLocation(leaf, child, &pb.Range{Start: &pb.Position{Line: 2, Character: 1}})

	outer := WithSourceLocation(InstructionFunc(func(ctx context.Context, s *State) error {
		return nested.Apply(ctx, s)
	}), parent, &pb.Range{Start: &pb.Position{Line: 1, Character: 1}})

	if err := outer.Apply(context.Background(), NewState()); err != nil {
		t.Fatalf("apply nested instruction: %v", err)
	}
	if len(got) != 2 {
		t.Fatalf("got %d source locations, want 2", len(got))
	}
	if got[0].SourceMap != parent {
		t.Fatal("outer source location was not preserved as the first location")
	}
	if got[1].SourceMap != child {
		t.Fatal("inner source location was not appended after the outer location")
	}
	if len(got[0].Ranges) != 1 || len(got[1].Ranges) != 1 {
		t.Fatalf("source ranges were not preserved: parent=%d child=%d", len(got[0].Ranges), len(got[1].Ranges))
	}
}

func TestWithConstraintsPreservesCustomConstraints(t *testing.T) {
	want := llb.WithCustomName("custom-language instruction")
	instr := WithConstraints(InstructionFunc(func(ctx context.Context, _ *State) error {
		got := LLBConstraints(ctx)
		if len(got) != 1 {
			t.Fatalf("got %d constraints, want 1", len(got))
		}
		constraints := llb.NewConstraints(got...)
		if constraints.Metadata.Description["llb.customname"] != "custom-language instruction" {
			t.Fatalf("custom name constraint was not preserved: %#v", constraints.Metadata.Description)
		}
		return nil
	}), want)

	if err := instr.Apply(context.Background(), NewState()); err != nil {
		t.Fatalf("apply instruction: %v", err)
	}
}

func TestWithSourceLocationAnnotatesBuiltInInstruction(t *testing.T) {
	source := llb.NewSourceMap(nil, "app.custom", "custom", []byte("workdir /app"))
	s := NewState()
	instr := WithSourceLocation(Workdir("/app"), source,
		&pb.Range{Start: &pb.Position{Line: 1, Character: 1}, End: &pb.Position{Line: 1, Character: 12}},
	)

	if err := instr.Apply(context.Background(), s); err != nil {
		t.Fatalf("apply WORKDIR: %v", err)
	}
	def, err := s.LLB.Marshal(context.Background())
	if err != nil {
		t.Fatalf("marshal LLB: %v", err)
	}
	if def.Source == nil {
		t.Fatal("marshaled LLB has no source map")
	}
	if len(def.Source.Infos) != 1 || def.Source.Infos[0].Filename != "app.custom" {
		t.Fatalf("unexpected source infos: %#v", def.Source.Infos)
	}
	if len(def.Source.Locations) == 0 {
		t.Fatal("marshaled LLB has no source locations")
	}
	for _, locations := range def.Source.Locations {
		if len(locations.Locations) == 0 {
			continue
		}
		location := locations.Locations[0]
		if location.SourceIndex != 0 || len(location.Ranges) != 1 {
			t.Fatalf("unexpected source location: %#v", location)
		}
		return
	}
	t.Fatal("source location map contains no location entries")
}

func TestNestedSourceLocationsReachSameLLBVertex(t *testing.T) {
	parent := llb.NewSourceMap(nil, "parent.lang", "custom", []byte("line one\nparent"))
	child := llb.NewSourceMap(nil, "child.lang", "custom", []byte("child"))
	s := NewState()

	childInstruction := WithSourceLocation(Workdir("/app"), child,
		&pb.Range{Start: &pb.Position{Line: 1, Character: 1}},
	)
	composite := InstructionFunc(func(ctx context.Context, s *State) error {
		return childInstruction.Apply(ctx, s)
	})
	instr := WithSourceLocation(composite, parent,
		&pb.Range{Start: &pb.Position{Line: 2, Character: 1}},
	)

	if err := instr.Apply(context.Background(), s); err != nil {
		t.Fatalf("apply nested instruction: %v", err)
	}
	def, err := s.LLB.Marshal(context.Background())
	if err != nil {
		t.Fatalf("marshal LLB: %v", err)
	}
	if def.Source == nil || len(def.Source.Infos) != 2 {
		t.Fatalf("got source infos %#v, want parent and child", def.Source)
	}

	seen := map[int32]bool{}
	for _, locations := range def.Source.Locations {
		for _, location := range locations.Locations {
			if len(location.Ranges) != 1 {
				t.Fatalf("got %d ranges, want 1", len(location.Ranges))
			}
			seen[location.SourceIndex] = true
		}
	}
	if !seen[0] || !seen[1] {
		t.Fatalf("nested source locations did not both reach the LLB vertex: %#v", seen)
	}
}

func TestWithSourceLocationScopesAllCompositeVertices(t *testing.T) {
	source := llb.NewSourceMap(nil, "composite.custom", "custom", []byte("workdir /work\nrun true"))
	rng := &pb.Range{
		Start: &pb.Position{Line: 1, Character: 1},
		End:   &pb.Position{Line: 2, Character: 8},
	}
	s := NewState()
	composite := InstructionFunc(func(ctx context.Context, s *State) error {
		if err := Workdir("/work").Apply(ctx, s); err != nil {
			return err
		}
		return Run(runopts.Exec("true"), runopts.Options{}).Apply(ctx, s)
	})

	instr := WithSourceLocation(composite, source, rng)
	if err := instr.Apply(context.Background(), s); err != nil {
		t.Fatalf("apply composite instruction: %v", err)
	}
	def, err := s.LLB.Marshal(context.Background())
	if err != nil {
		t.Fatalf("marshal LLB: %v", err)
	}
	assertSourceLocation(t, def, "composite.custom", rng)
	if len(def.Source.Locations) != 2 {
		t.Fatalf("got %d LLB vertices with source locations, want WORKDIR and RUN vertices", len(def.Source.Locations))
	}
}

func TestInstructionConstructorsAcceptLLBConstraints(t *testing.T) {
	rng := &pb.Range{
		Start: &pb.Position{Line: 3, Character: 1},
		End:   &pb.Position{Line: 3, Character: 19},
	}

	tests := []struct {
		name string
		run  func(*State, *llb.SourceMap) error
	}{
		{
			name: "FROM",
			run: func(s *State, source *llb.SourceMap) error {
				return From("alpine", dffrom.Options{}, source.Location([]*pb.Range{rng})).Apply(context.Background(), s)
			},
		},
		{
			name: "RUN",
			run: func(s *State, source *llb.SourceMap) error {
				return Run(runopts.ScriptString("build.sh", "#!/bin/sh\ntrue"), runopts.Options{}, source.Location([]*pb.Range{rng})).Apply(context.Background(), s)
			},
		},
		{
			name: "COPY",
			run: func(s *State, source *llb.SourceMap) error {
				return Copy(dfcopy.String("inline.txt", "copy"), dfcopy.Dest("/copy.txt"), dfcopy.Options{}, source.Location([]*pb.Range{rng})).Apply(context.Background(), s)
			},
		},
		{
			name: "ADD",
			run: func(s *State, source *llb.SourceMap) error {
				return Add(dfadd.String("inline.txt", "add"), dfadd.Dest("/add.txt"), dfadd.Options{}, source.Location([]*pb.Range{rng})).Apply(context.Background(), s)
			},
		},
		{
			name: "WORKDIR",
			run: func(s *State, source *llb.SourceMap) error {
				return Workdir("/work", source.Location([]*pb.Range{rng})).Apply(context.Background(), s)
			},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			source := llb.NewSourceMap(nil, "main.custom", "custom", []byte("line one\nline two\nsource instruction"))
			s := NewState()
			if err := tt.run(s, source); err != nil {
				t.Fatalf("apply instruction: %v", err)
			}

			def, err := s.LLB.Marshal(context.Background())
			if err != nil {
				t.Fatalf("marshal LLB: %v", err)
			}
			assertSourceLocation(t, def, "main.custom", rng)
			if len(def.Source.Locations) != 1 {
				t.Fatalf("got %d LLB vertices with source locations, want exactly the instruction's primary vertex", len(def.Source.Locations))
			}
		})
	}
}

func TestCopyLinkConstraintsAnnotateCopyAndMergeVertices(t *testing.T) {
	source := llb.NewSourceMap(nil, "copy-link.custom", "custom", []byte("copy inline.txt /copy.txt"))
	rng := &pb.Range{
		Start: &pb.Position{Line: 1, Character: 1},
		End:   &pb.Position{Line: 1, Character: 26},
	}
	s := NewState()
	instr := Copy(
		dfcopy.String("inline.txt", "copy"),
		dfcopy.Dest("/copy.txt"),
		dfcopy.Options{Link: true},
		source.Location([]*pb.Range{rng}),
	)
	if err := instr.Apply(context.Background(), s); err != nil {
		t.Fatalf("apply linked COPY: %v", err)
	}

	def, err := s.LLB.Marshal(context.Background())
	if err != nil {
		t.Fatalf("marshal LLB: %v", err)
	}
	assertSourceLocation(t, def, "copy-link.custom", rng)
	if len(def.Source.Locations) != 2 {
		t.Fatalf("got %d LLB vertices with source locations, want the linked FileOp and MergeOp", len(def.Source.Locations))
	}

	locatedFile, locatedMerge := false, false
	for _, dt := range def.Def {
		var op pb.Op
		if err := op.UnmarshalVT(dt); err != nil {
			t.Fatalf("unmarshal LLB op: %v", err)
		}
		if _, ok := def.Source.Locations[digest.FromBytes(dt).String()]; !ok {
			continue
		}
		switch {
		case op.GetFile() != nil:
			locatedFile = true
		case op.GetMerge() != nil:
			locatedMerge = true
		default:
			t.Fatalf("source location attached to unexpected LLB op: %T", op.Op)
		}
	}
	if !locatedFile || !locatedMerge {
		t.Fatalf("source locations should annotate both FileOp and MergeOp; file=%t merge=%t", locatedFile, locatedMerge)
	}
}

func assertSourceLocation(t *testing.T, def *llb.Definition, filename string, want *pb.Range) {
	t.Helper()
	if def.Source == nil {
		t.Fatal("marshaled LLB has no source map")
	}

	sourceIndex := -1
	for i, info := range def.Source.Infos {
		if info.Filename == filename {
			sourceIndex = i
			break
		}
	}
	if sourceIndex < 0 {
		t.Fatalf("source map %q is missing from %#v", filename, def.Source.Infos)
	}

	for _, locations := range def.Source.Locations {
		for _, location := range locations.Locations {
			if location.SourceIndex != int32(sourceIndex) {
				continue
			}
			for _, got := range location.Ranges {
				if got.GetStart().GetLine() == want.GetStart().GetLine() &&
					got.GetStart().GetCharacter() == want.GetStart().GetCharacter() &&
					got.GetEnd().GetLine() == want.GetEnd().GetLine() &&
					got.GetEnd().GetCharacter() == want.GetEnd().GetCharacter() {
					return
				}
			}
		}
	}
	t.Fatalf("source location for %q with range %v is missing from LLB definition", filename, want)
}

func TestLLBConstraintsReturnsIndependentSlice(t *testing.T) {
	source := llb.NewSourceMap(nil, "source.lang", "custom", []byte("source"))
	ctxInstr := WithSourceLocation(InstructionFunc(func(ctx context.Context, _ *State) error {
		first := LLBConstraints(ctx)
		first[0] = llb.WithCustomName("overwritten")
		second := LLBConstraints(ctx)
		got := llb.NewConstraints(second...).SourceLocations
		if len(got) != 1 || got[0].SourceMap != source {
			t.Fatal("mutating the returned constraints slice changed the active scope")
		}
		return nil
	}), source)

	if err := ctxInstr.Apply(context.Background(), NewState()); err != nil {
		t.Fatalf("apply instruction: %v", err)
	}
}

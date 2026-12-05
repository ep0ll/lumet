package llb_test

import (
	"testing"

	"github.com/ep0ll/lumet/yaegi/gen/llb"
	"github.com/ep0ll/lumet/yaegi/gen/llb/imagemetaresolver"
	"github.com/ep0ll/lumet/yaegi/gen/llb/llbbuild"
	"github.com/ep0ll/lumet/yaegi/gen/llb/sourceresolver"
)

func TestYaegiSymbolsPopulated(t *testing.T) {
	llbSyms := llb.Symbols["github.com/moby/buildkit/client/llb/llb"]
	if len(llbSyms) == 0 {
		t.Fatal("expected non-empty llb.Symbols")
	}
	for _, name := range []string{"Image", "Scratch", "State", "CopyInfo", "LinuxAmd64", "IgnoreCache", "_Output", "_Vertex"} {
		if _, ok := llbSyms[name]; !ok {
			t.Errorf("llb.Symbols missing %q", name)
		}
	}
	if len(imagemetaresolver.Symbols["github.com/moby/buildkit/client/llb/imagemetaresolver/imagemetaresolver"]) == 0 {
		t.Fatal("expected non-empty imagemetaresolver.Symbols")
	}
	if len(llbbuild.Symbols["github.com/moby/buildkit/client/llb/llbbuild/llbbuild"]) == 0 {
		t.Fatal("expected non-empty llbbuild.Symbols")
	}
	if len(sourceresolver.Symbols["github.com/moby/buildkit/client/llb/sourceresolver/sourceresolver"]) == 0 {
		t.Fatal("expected non-empty sourceresolver.Symbols")
	}
}

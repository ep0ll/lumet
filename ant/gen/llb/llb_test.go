package llb_test

import (
	"testing"

	"github.com/ep0ll/lumet/ant/gen/llb"
	"github.com/ep0ll/lumet/ant/gen/llb/imagemetaresolver"
	"github.com/ep0ll/lumet/ant/gen/llb/llbbuild"
	"github.com/ep0ll/lumet/ant/gen/llb/sourceresolver"
)

func TestAntNamespacesPopulated(t *testing.T) {
	if len(llb.Namespace.Funcs) == 0 || llb.Namespace.Signatures == "" {
		t.Fatal("expected non-empty llb.Namespace")
	}
	for _, name := range []string{"image", "scratch", "copy_info", "linux_amd64", "ignore_cache"} {
		if _, ok := llb.Namespace.Funcs[name]; !ok {
			t.Errorf("llb.Namespace.Funcs missing %q", name)
		}
	}
	if len(imagemetaresolver.Namespace.Funcs) == 0 {
		t.Fatal("expected non-empty imagemetaresolver.Namespace")
	}
	if len(llbbuild.Namespace.Funcs) == 0 {
		t.Fatal("expected non-empty llbbuild.Namespace")
	}
	if len(sourceresolver.Namespace.Funcs) == 0 {
		t.Fatal("expected non-empty sourceresolver.Namespace")
	}
}

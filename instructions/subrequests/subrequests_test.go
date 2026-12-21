package subrequests_test

import (
	"context"
	"testing"

	"github.com/dexnore/lumet/instructions"
	"github.com/dexnore/lumet/instructions/from"
	"github.com/dexnore/lumet/instructions/run"
	"github.com/dexnore/lumet/instructions/subrequests"
)

func TestSubrequests(t *testing.T) {
	ctx := context.Background()
	s, err := instructions.BuildStage(ctx, []instructions.Instruction{
		instructions.FromScratch(from.Options{As: "app"}),
		instructions.Arg(instructions.ArgDefault("VERSION", "1.0")),
		instructions.Env(instructions.Pair("API_TOKEN", "should-warn")),
		instructions.Run(run.Exec("/bin/true"), run.Options{
			Mounts: []run.Mount{
				run.SecretMount("mysecret", run.Required()),
				run.SSHMount(),
			},
		}),
	})
	if err != nil {
		t.Fatalf("BuildStage failed: %v", err)
	}

	o := subrequests.Outline(s)
	if len(o.Args) != 1 || o.Args[0].Name != "VERSION" || o.Args[0].Value != "1.0" {
		t.Errorf("unexpected Outline Args: %+v", o.Args)
	}
	if len(o.Secrets) != 1 || o.Secrets[0].Name != "mysecret" || !o.Secrets[0].Required {
		t.Errorf("unexpected Outline Secrets: %+v", o.Secrets)
	}
	if len(o.SSH) != 1 || o.SSH[0].Name != "default" {
		t.Errorf("unexpected Outline SSH: %+v", o.SSH)
	}

	tList := subrequests.ListTargets(s)
	if len(tList.Targets) != 1 || tList.Targets[0].Name != "app" || !tList.Targets[0].Default {
		t.Errorf("unexpected ListTargets: %+v", tList.Targets)
	}

	conv, err := subrequests.ConvertLLB(ctx, s)
	if err != nil || len(conv.Def) == 0 {
		t.Fatalf("ConvertLLB failed: %v (len=%d)", err, len(conv.Def))
	}

	lr := subrequests.Lint(s)
	if len(lr.Warnings) != 1 {
		t.Errorf("expected 1 lint warning for API_TOKEN, got %d", len(lr.Warnings))
	}
}

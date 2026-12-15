package gateway

import (
	"bytes"
	"context"
	"encoding/json"
	stderrors "errors"
	"testing"

	gwclient "github.com/moby/buildkit/frontend/gateway/client"
	"github.com/moby/buildkit/frontend/subrequests"
	lint "github.com/moby/buildkit/frontend/subrequests/lint"
	outline "github.com/moby/buildkit/frontend/subrequests/outline"
	targets "github.com/moby/buildkit/frontend/subrequests/targets"
	"github.com/moby/buildkit/solver/errdefs"
	"github.com/moby/buildkit/solver/pb"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
)

const testRevKey = "io.example.revision"

func imageConfig(t *testing.T, rev string) []byte {
	t.Helper()
	dt, err := json.Marshal(ocispecs.Image{Config: ocispecs.ImageConfig{Labels: map[string]string{testRevKey: rev}}})
	if err != nil {
		t.Fatal(err)
	}
	return dt
}

func newTestGateway(t *testing.T, opts map[string]string, resolvedRev string) Gateway {
	t.Helper()
	return New(opts,
		WithImageConfigResolver(ImageConfigResolverFunc(func(context.Context, string) ([]byte, error) {
			return imageConfig(t, resolvedRev), nil
		})),
		WithSelfMatcher(func(cfg ocispecs.Image) bool { return cfg.Config.Labels[testRevKey] == "self" }),
	)
}

func TestCapabilities(t *testing.T) {
	caps := DefaultCapabilities()
	tests := []struct {
		req         string
		wantErr     bool
		wantForward bool
	}{
		{"", false, false},
		{"moby.buildkit.frontend.inputs, moby.buildkit.frontend.contexts", false, false},
		{"unknown.cap", true, false},
		{"unknown.cap+forward", true, true},
		{"unknown.cap+forward,other.cap", true, false},
		{"moby.buildkit.frontend.inputs,unknown.cap+forward", true, true},
	}
	for _, tt := range tests {
		fwd, err := caps.Validate(tt.req)
		if (err != nil) != tt.wantErr || fwd != tt.wantForward {
			t.Errorf("Validate(%q) = (%v, %v), want (forward=%v, err=%v)", tt.req, fwd, err, tt.wantForward, tt.wantErr)
		}
	}
}

func TestForwardsToExternalFrontend(t *testing.T) {
	g := newTestGateway(t, map[string]string{KeySyntaxArg: " example/fe:1 --flag "}, "other")

	var got ExternalFrontend
	res, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		ExternalFrontend: func(_ context.Context, fe ExternalFrontend) (*gwclient.Result, error) {
			got = fe
			return gwclient.NewResult(), nil
		},
		Build: func(context.Context) (*gwclient.Result, error) {
			t.Fatal("Build must not run when forwarding")
			return nil, nil
		},
	})
	if err != nil || !handled || res == nil {
		t.Fatalf("got (%v, %v, %v)", res, handled, err)
	}
	if got.Ref != "example/fe:1" || got.Cmdline != "example/fe:1 --flag" {
		t.Fatalf("unexpected frontend %+v", got)
	}
}

func TestSelfImageBuildsLocally(t *testing.T) {
	g := newTestGateway(t, map[string]string{KeySyntaxArg: "example/fe:1"}, "self")

	built := false
	_, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		ExternalFrontend: func(context.Context, ExternalFrontend) (*gwclient.Result, error) {
			t.Fatal("must not forward to ourselves")
			return nil, nil
		},
		Build: func(context.Context) (*gwclient.Result, error) { built = true; return gwclient.NewResult(), nil },
	})
	if err != nil || handled || !built {
		t.Fatalf("handled=%v built=%v err=%v", handled, built, err)
	}
}

func TestCmdlineDisablesForwarding(t *testing.T) {
	g := New(map[string]string{KeyCmdline: "x", KeySyntaxArg: "example/fe:1"},
		WithImageConfigResolver(ImageConfigResolverFunc(func(context.Context, string) ([]byte, error) {
			t.Fatal("resolver must not be called for a forwarded build")
			return nil, nil
		})),
		WithSelfMatcher(func(ocispecs.Image) bool { return false }),
	)
	_, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		ExternalFrontend: func(context.Context, ExternalFrontend) (*gwclient.Result, error) {
			t.Fatal("must not forward twice")
			return nil, nil
		},
		Build: func(context.Context) (*gwclient.Result, error) { return gwclient.NewResult(), nil },
	})
	if err != nil || handled {
		t.Fatalf("handled=%v err=%v", handled, err)
	}
}

func TestForwardedErrorWithSourceIsNotSwallowed(t *testing.T) {
	g := newTestGateway(t, map[string]string{KeySyntaxArg: "example/fe:1"}, "other")

	withSrc := errdefs.WithSource(stderrors.New("boom"), &errdefs.Source{Info: &pb.SourceInfo{}})
	_, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		ExternalFrontend: func(context.Context, ExternalFrontend) (*gwclient.Result, error) { return nil, withSrc },
	})
	if err == nil || !handled {
		t.Fatalf("error was swallowed: handled=%v err=%v", handled, err)
	}
}

func TestForwardedErrorWithoutSourceIsAnnotated(t *testing.T) {
	g := newTestGateway(t, map[string]string{KeySyntaxArg: "example/fe:1"}, "other")

	_, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		ExternalFrontend: func(context.Context, ExternalFrontend) (*gwclient.Result, error) {
			return nil, stderrors.New("boom")
		},
	})
	if err == nil || handled {
		t.Fatalf("handled=%v err=%v", handled, err)
	}
	if want := "failed with " + KeySyntaxArg + " = example/fe:1"; !bytes.Contains([]byte(err.Error()), []byte(want)) {
		t.Fatalf("error %q does not contain %q", err, want)
	}
}

func TestDescribeListsEveryHandler(t *testing.T) {
	g := New(map[string]string{KeyRequestID: subrequests.RequestSubrequestsDescribe})

	res, handled, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		Outline:     func(context.Context) (*outline.Outline, error) { return nil, nil },
		ListTargets: func(context.Context) (*targets.List, error) { return nil, nil },
		Lint:        func(context.Context) (*lint.LintResults, error) { return nil, nil },
	})
	if err != nil || !handled {
		t.Fatalf("handled=%v err=%v", handled, err)
	}
	dt := res.Metadata["result.json"]
	for _, name := range []string{
		outline.SubrequestsOutlineDefinition.Name,
		targets.SubrequestsTargetsDefinition.Name,
		lint.SubrequestLintDefinition.Name,
		subrequests.SubrequestsDescribeDefinition.Name,
	} {
		if !bytes.Contains(dt, []byte(name)) {
			t.Errorf("describe output is missing %q", name)
		}
	}
}

func TestUnsupportedSubrequestDoesNotBuild(t *testing.T) {
	g := New(map[string]string{KeyRequestID: outline.SubrequestsOutlineDefinition.Name})

	_, _, err := g.HandleRequest(context.Background(), nil, RequestHandler{
		Build: func(context.Context) (*gwclient.Result, error) {
			t.Fatal("a subrequest must never trigger a full build")
			return nil, nil
		},
	})
	if err == nil {
		t.Fatal("expected an error for an unsupported subrequest")
	}
}

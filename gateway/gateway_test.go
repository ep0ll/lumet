package gateway

import (
	"context"
	"errors"
	"testing"

	"github.com/moby/buildkit/client/llb"
	gwclient "github.com/moby/buildkit/frontend/gateway/client"
	"github.com/moby/buildkit/frontend/subrequests"
	"github.com/moby/buildkit/frontend/subrequests/targets"
	"github.com/moby/buildkit/solver/pb"
)

type stubClient struct {
	gwclient.Client
	opts gwclient.BuildOpts
}

func (s *stubClient) BuildOpts() gwclient.BuildOpts {
	return s.opts
}

type stubSource struct {
	sm *llb.SourceMap
}

func (s stubSource) Sources() *llb.SourceMap { return s.sm }
func (s stubSource) WarnSources(context.Context, string, gwclient.WarnOpts) {
}

func TestValidateCaps(t *testing.T) {
	enabled := DefaultEnabledCaps()

	if forward, err := ValidateCaps("moby.buildkit.frontend.inputs", enabled); err != nil || forward {
		t.Fatalf("expected valid cap, got forward=%v err=%v", forward, err)
	}
	if forward, err := ValidateCaps("unknown.cap", enabled); err == nil || forward {
		t.Fatalf("expected error without forward, got forward=%v err=%v", forward, err)
	}
	if forward, err := ValidateCaps("unknown.cap+forward", enabled); err == nil || !forward {
		t.Fatalf("expected forward=true and error, got forward=%v err=%v", forward, err)
	}
}

func TestHandleRequestExternalFrontendCustomErrorWrapper(t *testing.T) {
	client := &stubClient{opts: gwclient.BuildOpts{Opts: map[string]string{}}}
	src := stubSource{sm: &llb.SourceMap{Filename: "Build.star", Data: []byte("# syntax=example/fe:1\n")}}

	sentinel := errors.New("boom")
	wrappedErr := errors.New("custom-wrapped")
	var wrapperCalled bool

	detector := NewSyntaxDetector("", func(data []byte) (string, []*pb.Range, bool) {
		return "example/fe:1", []*pb.Range{{Start: &pb.Position{Line: 1}}}, true
	}, nil)

	gw := New(client,
		WithFrontendDetector(detector),
		WithErrorWrapper(func(err error, sm *llb.SourceMap, ranges []*pb.Range) error {
			wrapperCalled = true
			if !errors.Is(err, sentinel) || sm.Filename != "Build.star" || len(ranges) != 1 {
				t.Fatalf("unexpected wrap args: err=%v sm=%v ranges=%v", err, sm, ranges)
			}
			return wrappedErr
		}),
	)

	_, handled, err := gw.HandleRequest(context.Background(), src, RequestHandler{
		ExternalFrontend: func(ctx context.Context, ref string) (*gwclient.Result, error) {
			if ref != "example/fe:1" {
				t.Fatalf("unexpected ref: %s", ref)
			}
			return nil, sentinel
		},
	})
	if handled {
		t.Fatalf("expected handled=false on error")
	}
	if !wrapperCalled || !errors.Is(err, wrappedErr) {
		t.Fatalf("expected custom wrapped error, got wrapperCalled=%v err=%v", wrapperCalled, err)
	}
}

func TestHandleRequestSubrequestsAndBuild(t *testing.T) {
	// Describe
	client := &stubClient{opts: gwclient.BuildOpts{Opts: map[string]string{
		KeyRequestID: subrequests.RequestSubrequestsDescribe,
	}}}
	gw := New(client)
	res, handled, err := gw.HandleRequest(context.Background(), nil, RequestHandler{
		ListTargets: func(ctx context.Context) (*targets.List, error) {
			return &targets.List{}, nil
		},
		Custom: map[string]SubrequestHandler{
			"starlark.custom": {
				Definition: subrequests.Request{Name: "starlark.custom", Version: "1.0.0"},
				Handle: func(ctx context.Context) (*gwclient.Result, error) {
					return gwclient.NewResult(), nil
				},
			},
		},
	})
	if err != nil || !handled || res == nil {
		t.Fatalf("describe failed: res=%v handled=%v err=%v", res, handled, err)
	}

	// Custom subrequest
	client.opts.Opts[KeyRequestID] = "starlark.custom"
	res, handled, err = gw.HandleRequest(context.Background(), nil, RequestHandler{
		Custom: map[string]SubrequestHandler{
			"starlark.custom": {
				Definition: subrequests.Request{Name: "starlark.custom", Version: "1.0.0"},
				Handle: func(ctx context.Context) (*gwclient.Result, error) {
					r := gwclient.NewResult()
					r.Metadata = map[string][]byte{"ok": []byte("1")}
					return r, nil
				},
			},
		},
	})
	if err != nil || !handled || string(res.Metadata["ok"]) != "1" {
		t.Fatalf("custom subrequest failed: res=%v handled=%v err=%v", res, handled, err)
	}

	// Default build
	delete(client.opts.Opts, KeyRequestID)
	var built bool
	_, handled, err = gw.HandleRequest(context.Background(), nil, RequestHandler{
		Build: func(ctx context.Context) (*gwclient.Result, error) {
			built = true
			return gwclient.NewResult(), nil
		},
	})
	if err != nil || handled || !built {
		t.Fatalf("default build failed: built=%v handled=%v err=%v", built, handled, err)
	}
}

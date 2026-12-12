package main

/*
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>

typedef int32_t (*llb_sourceresolver_rust_resolve_fn)(
    uintptr_t,
    const uint8_t *, size_t,
    const uint8_t *, size_t,
    uint8_t **, size_t *,
    uint8_t **, size_t *);

typedef void (*llb_sourceresolver_rust_release_fn)(uintptr_t);

static int32_t llb_sourceresolver_invoke_rust(
    uintptr_t callback, uintptr_t userdata,
    const uint8_t *op, size_t op_len,
    const uint8_t *opt, size_t opt_len,
    uint8_t **response, size_t *response_len,
    uint8_t **error, size_t *error_len) {
    if (callback == 0) {
        return -1;
    }
    return ((llb_sourceresolver_rust_resolve_fn)callback)(
        userdata, op, op_len, opt, opt_len,
        response, response_len, error, error_len);
}

static void llb_sourceresolver_release_rust(uintptr_t callback, uintptr_t userdata) {
    if (callback != 0) {
        ((llb_sourceresolver_rust_release_fn)callback)(userdata);
    }
}
*/
import "C"

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"runtime"
	"unsafe"

	pkg "github.com/moby/buildkit/client/llb/sourceresolver"
	"github.com/moby/buildkit/solver/pb"
	ocispecs "github.com/opencontainers/image-spec/specs-go/v1"
	spb "github.com/moby/buildkit/sourcepolicy/pb"
	"google.golang.org/protobuf/proto"
)

type rustMetaResolver struct {
	userdata uintptr
	resolve  uintptr
	release  uintptr
}

func newRustMetaResolver(userdata, resolve, release uintptr) *rustMetaResolver {
	r := &rustMetaResolver{userdata: userdata, resolve: resolve, release: release}
	runtime.SetFinalizer(r, func(value *rustMetaResolver) {
		C.llb_sourceresolver_release_rust(
			C.uintptr_t(value.release),
			C.uintptr_t(value.userdata),
		)
	})
	return r
}

func (r *rustMetaResolver) ResolveSourceMetadata(
	ctx context.Context,
	op *pb.SourceOp,
	opt pkg.Opt,
) (*pkg.MetaResponse, error) {
	if r == nil || r.resolve == 0 {
		return nil, errors.New("Rust MetaResolver callback is unavailable")
	}
	if ctx != nil {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
	}
	if op == nil {
		return nil, errors.New("source operation is nil")
	}

	opBytes, err := proto.Marshal(op)
	if err != nil {
		return nil, fmt.Errorf("marshal source operation: %w", err)
	}
	optBytes, err := marshalRustResolverOpt(opt)
	if err != nil {
		return nil, fmt.Errorf("marshal source resolver options: %w", err)
	}

	var opPtr, optPtr unsafe.Pointer
	if len(opBytes) != 0 {
		opPtr = C.CBytes(opBytes)
		defer C.free(opPtr)
	}
	if len(optBytes) != 0 {
		optPtr = C.CBytes(optBytes)
		defer C.free(optPtr)
	}

	var response, callbackError *C.uint8_t
	var responseLen, callbackErrorLen C.size_t
	status := C.llb_sourceresolver_invoke_rust(
		C.uintptr_t(r.resolve),
		C.uintptr_t(r.userdata),
		(*C.uint8_t)(opPtr),
		C.size_t(len(opBytes)),
		(*C.uint8_t)(optPtr),
		C.size_t(len(optBytes)),
		&response,
		&responseLen,
		&callbackError,
		&callbackErrorLen,
	)
	runtime.KeepAlive(r)

	if response != nil {
		defer C.free(unsafe.Pointer(response))
	}
	if callbackError != nil {
		defer C.free(unsafe.Pointer(callbackError))
	}

	if ctx != nil {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
	}
	if status != 0 {
		message := string(copyRustBuffer(callbackError, callbackErrorLen))
		if message == "" {
			message = "Rust MetaResolver callback failed"
		}
		return nil, errors.New(message)
	}

	var wire rustMetaResponse
	if err := json.Unmarshal(copyRustBuffer(response, responseLen), &wire); err != nil {
		return nil, fmt.Errorf("decode Rust MetaResolver response: %w", err)
	}

	var sourceOp *pb.SourceOp
	if wire.Op != nil {
		sourceOp = new(pb.SourceOp)
		if err := proto.Unmarshal(wire.Op, sourceOp); err != nil {
			return nil, fmt.Errorf("decode resolved source operation: %w", err)
		}
	}

	return &pkg.MetaResponse{
		Op:    sourceOp,
		Image: wire.Image,
		Git:   wire.Git,
		HTTP:  wire.HTTP,
	}, nil
}

func copyRustBuffer(ptr *C.uint8_t, length C.size_t) []byte {
	if ptr == nil || length == 0 {
		return nil
	}
	return append([]byte(nil), unsafe.Slice((*byte)(unsafe.Pointer(ptr)), int(length))...)
}

type rustResolverOpt struct {
	LogName        string                    `json:"logName"`
	SourcePolicies [][]byte                  `json:"sourcePolicies"`
	ImageOpt       *rustResolverImageOpt     `json:"imageOpt,omitempty"`
	OCILayoutOpt   *rustResolverOCILayoutOpt `json:"ociLayoutOpt,omitempty"`
	GitOpt         *rustResolverGitOpt       `json:"gitOpt,omitempty"`
	HTTPOpt        *rustResolverHTTPOpt      `json:"httpOpt,omitempty"`
}

type rustResolverPlatform struct {
	Architecture string   `json:"architecture"`
	OS           string   `json:"os"`
	Variant      string   `json:"variant,omitempty"`
	OSVersion    string   `json:"os.version,omitempty"`
	OSFeatures   []string `json:"os.features,omitempty"`
}

type rustResolverImageOpt struct {
	Platform            *rustResolverPlatform `json:"platform,omitempty"`
	ResolveMode         string                `json:"resolveMode,omitempty"`
	NoConfig            bool                  `json:"noConfig,omitempty"`
	AttestationChain    bool                  `json:"attestationChain,omitempty"`
	ResolveAttestations []string              `json:"resolveAttestations,omitempty"`
}

type rustResolverOCILayoutOpt struct {
	Platform *rustResolverPlatform           `json:"platform,omitempty"`
	Store    rustResolverImageConfigOptStore `json:"store"`
}

type rustResolverImageConfigOptStore struct {
	SessionID string `json:"sessionId,omitempty"`
	StoreID   string `json:"storeId,omitempty"`
}

type rustResolverGitOpt struct {
	ReturnObject bool `json:"returnObject,omitempty"`
}

type rustResolverHTTPOpt struct {
	ChecksumReq *rustResolverHTTPChecksumRequest `json:"checksumReq,omitempty"`
}

type rustResolverHTTPChecksumRequest struct {
	Algo   int32  `json:"algo"`
	Suffix []byte `json:"suffix,omitempty"`
}

func rustResolverPlatformFromOCI(value *ocispecs.Platform) *rustResolverPlatform {
	if value == nil {
		return nil
	}
	return &rustResolverPlatform{
		Architecture: value.Architecture,
		OS:           value.OS,
		Variant:      value.Variant,
		OSVersion:    value.OSVersion,
		OSFeatures:   append([]string(nil), value.OSFeatures...),
	}
}

func marshalRustResolverOpt(opt pkg.Opt) ([]byte, error) {
	wire := rustResolverOpt{\n\t\tLogName: opt.LogName,\n\t\tSourcePolicies: make([][]byte, 0, len(opt.SourcePolicies)),\n\t}

	for _, policy := range opt.SourcePolicies {
		if policy == nil {
			continue
		}
		encoded, err := proto.Marshal(policy)
		if err != nil {
			return nil, fmt.Errorf("marshal source policy: %w", err)
		}
		wire.SourcePolicies = append(wire.SourcePolicies, encoded)
	}

	if value := opt.ImageOpt; value != nil {
		wire.ImageOpt = &rustResolverImageOpt{
			Platform:            rustResolverPlatformFromOCI(value.Platform),
			ResolveMode:         value.ResolveMode,
			NoConfig:            value.NoConfig,
			AttestationChain:    value.AttestationChain,
			ResolveAttestations: append([]string(nil), value.ResolveAttestations...),
		}
	}
	if value := opt.OCILayoutOpt; value != nil {
		wire.OCILayoutOpt = &rustResolverOCILayoutOpt{
			Platform: rustResolverPlatformFromOCI(value.Platform),
			Store: rustResolverImageConfigOptStore{
				SessionID: value.Store.SessionID,
				StoreID:   value.Store.StoreID,
			},
		}
	}
	if value := opt.GitOpt; value != nil {
		wire.GitOpt = &rustResolverGitOpt{ReturnObject: value.ReturnObject}
	}
	if value := opt.HTTPOpt; value != nil {
		wire.HTTPOpt = &rustResolverHTTPOpt{}
		if value.ChecksumReq != nil {
			wire.HTTPOpt.ChecksumReq = &rustResolverHTTPChecksumRequest{
				Algo:   int32(value.ChecksumReq.Algo),
				Suffix: append([]byte(nil), value.ChecksumReq.Suffix...),
			}
		}
	}

	return json.Marshal(wire)
}


func unmarshalRustResolverOpt(encoded []byte) (pkg.Opt, error) {
	var wire rustResolverOpt
	if err := json.Unmarshal(encoded, &wire); err != nil {
		return pkg.Opt{}, fmt.Errorf("decode options: %w", err)
	}

	opt := pkg.Opt{LogName: wire.LogName}
	for _, encodedPolicy := range wire.SourcePolicies {
		policy := new(spb.Policy)
		if err := proto.Unmarshal(encodedPolicy, policy); err != nil {
			return pkg.Opt{}, fmt.Errorf("decode source policy: %w", err)
		}
		opt.SourcePolicies = append(opt.SourcePolicies, policy)
	}

	if value := wire.ImageOpt; value != nil {
		opt.ImageOpt = &pkg.ResolveImageOpt{
			Platform:            rustResolverPlatformToOCI(value.Platform),
			ResolveMode:         value.ResolveMode,
			NoConfig:            value.NoConfig,
			AttestationChain:    value.AttestationChain,
			ResolveAttestations: append([]string(nil), value.ResolveAttestations...),
		}
	}
	if value := wire.OCILayoutOpt; value != nil {
		opt.OCILayoutOpt = &pkg.ResolveOCILayoutOpt{
			Platform: rustResolverPlatformToOCI(value.Platform),
			Store: pkg.ResolveImageConfigOptStore{
				SessionID: value.Store.SessionID,
				StoreID:   value.Store.StoreID,
			},
		}
	}
	if value := wire.GitOpt; value != nil {
		opt.GitOpt = &pkg.ResolveGitOpt{ReturnObject: value.ReturnObject}
	}
	if value := wire.HTTPOpt; value != nil {
		opt.HTTPOpt = &pkg.ResolveHTTPOpt{}
		if value.ChecksumReq != nil {
			opt.HTTPOpt.ChecksumReq = &pkg.ResolveHTTPChecksumRequest{
				Algo:   pkg.ResolveHTTPChecksumAlgo(value.ChecksumReq.Algo),
				Suffix: append([]byte(nil), value.ChecksumReq.Suffix...),
			}
		}
	}

	return opt, nil
}

func rustResolverPlatformToOCI(value *rustResolverPlatform) *ocispecs.Platform {
	if value == nil {
		return nil
	}
	return &ocispecs.Platform{
		Architecture: value.Architecture,
		OS:           value.OS,
		Variant:      value.Variant,
		OSVersion:    value.OSVersion,
		OSFeatures:   append([]string(nil), value.OSFeatures...),
	}
}

type rustMetaResponse struct {
	Op    []byte                    `json:"op"`
	Image *pkg.ResolveImageResponse `json:"image,omitempty"`
	Git   *pkg.ResolveGitResponse   `json:"git,omitempty"`
	HTTP  *pkg.ResolveHTTPResponse  `json:"http,omitempty"`
}

var _ pkg.MetaResolver = (*rustMetaResolver)(nil)

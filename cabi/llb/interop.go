package main

/*
#include <stdint.h>
#include <stdlib.h>
*/
import "C"

import (
	"unsafe"

	rt "github.com/ep0ll/lumet/cabi/runtime"
	pkg "github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/solver/pb"
	"google.golang.org/protobuf/proto"
)

// llb_Definition_Bytes serializes a Go Definition into protobuf bytes.
// The returned buffer is owned by C and must be released with llb_string_free.
// outErr receives a runtime error handle on failure.
//
// This is intentionally an additive ABI helper: protobuf messages are not
// represented as Go runtime handles in the Rust façade, so bytes are the
// stable boundary between the two runtimes.
//
//export llb_Definition_Bytes
func llb_Definition_Bytes(def C.uint64_t, outLen *C.int64_t, outErr *C.uint64_t) unsafe.Pointer {
	definition, ok := rt.Get[*pb.Definition](uint64(def))
	if !ok || definition == nil {
		definition = &pb.Definition{}
	}
	data, err := proto.Marshal(definition)
	if err != nil {
		if outErr != nil {
			*outErr = C.uint64_t(rt.Put(err))
		}
		return nil
	}
	if outLen != nil {
		*outLen = C.int64_t(len(data))
	}
	return C.CBytes(data)
}

//export llb_slice_string_new
func llb_slice_string_new(items **C.char, length C.int64_t) C.uint64_t {
	if items == nil || length <= 0 {
		return C.uint64_t(rt.Put([]string{}))
	}
	values := unsafe.Slice(items, int(length))
	result := make([]string, len(values))
	for i, item := range values {
		if item != nil {
			result[i] = C.GoString(item)
		}
	}
	return C.uint64_t(rt.Put(result))
}

//export llb_slice_handle_new
func llb_slice_handle_new(items *C.uint64_t, length C.int64_t) C.uint64_t {
	if items == nil || length <= 0 {
		return C.uint64_t(rt.Put([]uint64{}))
	}
	values := unsafe.Slice(items, int(length))
	result := make([]uint64, len(values))
	for i, value := range values {
		result[i] = uint64(value)
	}
	return C.uint64_t(rt.Put(result))
}

//export llb_slice_len
func llb_slice_len(handle C.uint64_t) C.int64_t {
	if values, ok := rt.Get[[]string](uint64(handle)); ok {
		return C.int64_t(len(values))
	}
	if values, ok := rt.Get[[]uint64](uint64(handle)); ok {
		return C.int64_t(len(values))
	}
	return 0
}

//export llb_slice_string_at
func llb_slice_string_at(handle C.uint64_t, index C.int64_t) *C.char {
	values, ok := rt.Get[[]string](uint64(handle))
	if !ok || index < 0 || int(index) >= len(values) {
		return nil
	}
	return C.CString(values[index])
}

// Keep the package's protobuf import and C allocator visible to cgo even when
// the generator changes the surrounding exported files.
var _ = proto.Marshal
var _ = unsafe.Pointer(nil)
var _ = pkg.NewDefinitionOp

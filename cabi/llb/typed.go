package main

/*
#include <stdint.h>
#include <stdbool.h>
*/
import "C"

import (
	"unsafe"

	rt "github.com/dexnore/lumet/cabi/runtime"
	pkg "github.com/moby/buildkit/client/llb"
	"github.com/moby/buildkit/solver/pb"
	"google.golang.org/protobuf/proto"
)

//export llb_NewDefinitionOp_FromBytes
func llb_NewDefinitionOp_FromBytes(data unsafe.Pointer, dataLen C.int64_t, outErr *C.uint64_t) C.uint64_t {
	var def pb.Definition
	if data != nil && dataLen > 0 {
		if err := proto.Unmarshal(C.GoBytes(data, C.int(dataLen)), &def); err != nil {
			if outErr != nil {
				*outErr = C.uint64_t(rt.Put(err))
			}
			return 0
		}
	}
	op, err := pkg.NewDefinitionOp(&def)
	if err != nil {
		if outErr != nil {
			*outErr = C.uint64_t(rt.Put(err))
		}
		return 0
	}
	return C.uint64_t(rt.Put(op))
}

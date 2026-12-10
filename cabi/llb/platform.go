// C ABI constructor for the OCI platform handle consumed by LLB and image metadata options.
package main

/*
#include <stdint.h>
*/
import "C"

import (
	rt "github.com/ep0ll/lumet/cabi/runtime"
	v1 "github.com/opencontainers/image-spec/specs-go/v1"
)

//export llb_NewPlatform
func llb_NewPlatform(os, architecture, variant, osVersion *C.char, osFeatures C.uint64_t) C.uint64_t {
	var features []string
	if osFeatures != 0 {
		if values, ok := rt.Get[[]string](uint64(osFeatures)); ok {
			features = values
		}
	}

	platform := &v1.Platform{
		OS:           C.GoString(os),
		Architecture: C.GoString(architecture),
		Variant:      C.GoString(variant),
		OSVersion:    C.GoString(osVersion),
		OSFeatures:   features,
	}
	return C.uint64_t(rt.Put(platform))
}

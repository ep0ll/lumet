package main

/*
#include <stdint.h>
*/
import "C"

import (
	rt "github.com/ep0ll/lumet/cabi/runtime"
	pkg "github.com/moby/buildkit/client/llb/sourceresolver"
)

//export llb_sourceresolver_NewRustMetaResolver
func llb_sourceresolver_NewRustMetaResolver(
	userdata C.uint64_t,
	resolve C.uint64_t,
	release C.uint64_t,
) C.uint64_t {
	if userdata == 0 || resolve == 0 || release == 0 {
		return 0
	}

	resolver := newRustMetaResolver(uintptr(userdata), uintptr(resolve), uintptr(release))
	return C.uint64_t(rt.Put(pkg.MetaResolver(resolver)))
}

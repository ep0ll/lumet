package main

/*
#include <stdint.h>
*/
import "C"

import (
	"fmt"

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

//export llb_sourceresolver_NewOptFromJSON
func llb_sourceresolver_NewOptFromJSON(encoded *C.char, outErr *C.uint64_t) C.uint64_t {
	if outErr != nil {
		*outErr = 0
	}
	if encoded == nil {
		if outErr != nil {
			*outErr = C.uint64_t(rt.Put(fmt.Errorf("options JSON is nil")))
		}
		return 0
	}

	opt, err := unmarshalRustResolverOpt([]byte(C.GoString(encoded)))
	if err != nil {
		if outErr != nil {
			*outErr = C.uint64_t(rt.Put(err))
		}
		return 0
	}
	return C.uint64_t(rt.Put(opt))
}

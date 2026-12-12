# lumet

The Go implementation of Lumet and its generators.

The Rust SDK lives in [ep0ll/lumet-rs](https://github.com/ep0ll/lumet-rs).
This repository remains the source of the Go implementation and C ABI
wrappers.

- `make generate-cabi` generates the Go C ABI wrappers and builds the
  per-namespace native shared libraries used by the existing dynamic bridge.
- `make generate-rust` additionally emits the raw Rust ABI declarations and
  builds `libllb_bundle`, a unified Go shared library containing the LLB,
  nested-build, source-resolver, and image-metadata exports.

The Rust bundle is important: all four namespaces must share one Go runtime
and one `cabi/runtime` handle registry. Separate Go `c-shared` libraries each
contain their own copy of package-level state and cannot safely exchange
opaque handles.

The BuildKit dependency is pinned in this repository's `go.mod`
(`github.com/moby/buildkit`). No Git submodule is needed; the Rust SDK's
build script downloads the pinned Go module and locates its `client/llb`
source through the Go module cache.

Use [ep0ll/lumet-rs](https://github.com/ep0ll/lumet-rs) for the public Rust
crates, Rust examples, and Rust integration tests.


## Yaegi integration

The Yaegi interpreter and its generated reflection exports live in
[ep0ll/lumet-golang](https://github.com/ep0ll/lumet-golang). This repository
continues to own the reusable BuildKit frontend helpers: `builder/`,
`context/`, `frontend/`, `instructions/`, `sbom/`, and `solver/`.
Those packages are ordinary Go APIs and are not coupled to Yaegi. The
Yaegi repository consumes them as a Go module dependency.


## Starlark integration

The Starlark binding generator, generated BuildKit/Lumet wrappers, and Go↔Starlark runtime now live in [ep0ll/lumet-starlark](https://github.com/ep0ll/lumet-starlark). That repository consumes the reusable `context/` and `instructions/` APIs from this module; those packages remain here and are not coupled to Starlark.

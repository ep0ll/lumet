# lumet

The Go implementation of Lumet and its generators.

The Rust SDK lives in [dexnore/lumet-rs](https://github.com/dexnore/lumet-rs).
This repository remains the source of the reusable Go BuildKit frontend
helpers and the Go C ABI used by the Rust SDK.

- `make generate-cabi` generates Go C ABI wrappers and builds native shared
  libraries for the Rust bridge.
- `make generate-rust` additionally emits raw Rust ABI declarations and builds
  the unified `libllb_bundle` shared library.
- BuildKit's Go module is pinned in `go.mod`; the Rust SDK resolves that
  version from the Go module cache.

The Go C ABI bundle is intentionally separate from the Ant integration. The
Ant language generator, Go-to-Ant value conversion, and generated Ant
namespaces have moved to [dexnore/lumet-ant](https://github.com/dexnore/lumet-ant).
Ant uses the in-process `ant.HostFunc` API; it does not use the Rust C ABI.

## Yaegi integration

The Yaegi interpreter and its generated reflection exports live in
[dexnore/lumet-golang](https://github.com/dexnore/lumet-golang). This repository
continues to own the reusable BuildKit frontend helpers:
`builder/`, `context/`, `frontend/`, `instructions/`, `result/`,
`sbom/`, and `solver/`. Those packages are ordinary Go APIs and are not
coupled to Yaegi.

## Starlark integration

The Starlark binding generator, generated BuildKit/Lumet wrappers, and
Go↔Starlark runtime live in
[dexnore/lumet-starlark](https://github.com/dexnore/lumet-starlark). That
repository consumes reusable `context/` and `instructions/` APIs from this
module; those packages remain here and are not coupled to Starlark.

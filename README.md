# lumet

The Go implementation of Lumet and its generators.

The Rust SDK has moved to [ep0ll/lumet-rs](https://github.com/ep0ll/lumet-rs).
This repository remains the source of the Go implementation and C ABI
runtime. The Rust workspace and its high-level API are maintained separately.

- `make generate-cabi` generates the Go C ABI and builds the native shared
  libraries used by the Rust SDK.
- `make generate-rust` additionally emits the low-level Rust ABI declarations
  into the ignored `cabi/rust/` staging directory. The separate Rust
  repository imports those generated files into its `sys/*` crates with
  `scripts/update-sys-bindings.sh`.

Use the Rust repository for the public Rust API, examples, and Rust tests.

# llb-rs

High-level async Rust API over the generated C-ABI bindings in `../cabi/rust/*`.
The workspace entry point is `rust/crates`; the old standalone
`rust/llb-highlevel` crate is intentionally not used.
Layout mirrors `buildkit/client/llb` (one module per Go file):

```
crates/llb                 async.rs definition.rs diff.rs exec.rs fileop.rs marshal.rs merge.rs
                           meta.rs passthrough.rs resolver.rs source.rs sourcemap.rs state.rs support.rs
crates/llbbuild            llbbuild.rs
crates/sourceresolver      imageresolver.rs types.rs
crates/imagemetaresolver   resolver.rs
```
Place this folder next to `cabi/` (repo root). Dependency order: llb <- {llbbuild, sourceresolver, imagemetaresolver}.

## Go ABI additions
- `llb_Definition_Bytes`, `llb_slice_string_new`, `llb_slice_handle_new`, `llb_slice_len`,
  `llb_slice_string_at` are exported by `cabi/llb/interop.go`.
- `llb_sourceresolver_bytes_data` (sourceresolver/src/lib.rs)
- `llb_PassthroughInputs_New` (passthrough.rs); constructors for sourceresolver `Opt`/`SourceOp`
  handles; a handle constructor for image `ResolveMode`.

## Assumptions
Option handles are borrowed (not consumed) by Go; handles from different generated runtimes
(llb / imagemetaresolver / llbbuild / sourceresolver) are accepted by each other.
The Go shared libraries are produced by `make generate-cabi`; Rust crates are
checked with `cargo check --workspace --offline`.

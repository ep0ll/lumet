# BuildKit examples in Rust

These binaries use the Rust façade in `rust/crates`, which calls BuildKit's
generated Go C ABI underneath and emits the same protobuf LLB definition to
stdout as the corresponding Go examples.

```text
buildkit0       examples/buildkit0/buildkit.go
buildkit1       examples/buildkit1/buildkit.go
buildkit2       examples/buildkit2/buildkit.go
buildkit3       examples/buildkit3/buildkit.go
buildkit4       examples/buildkit4/buildkit.go
nested-llb      examples/nested-llb/main.go
gobuild         examples/gobuild/main.go (the executable graph is reproduced directly)
consistenthash  examples/kubernetes/consistenthash/main.go
```

Run a graph example after building the Go ABI libraries:

```bash
make generate-cabi
cargo run --manifest-path rust/Cargo.toml --bin buildkit4 --offline > definition.pb
```

The Dockerfile/frontend example and the Kubernetes, systemd, certificate,
and daemonless-shell examples are operational BuildKit-client/deployment
artifacts rather than `client/llb` graph programs. They are not silently
rewritten as LLB-only programs; porting those requires the separate BuildKit
client/session/frontend C ABI.

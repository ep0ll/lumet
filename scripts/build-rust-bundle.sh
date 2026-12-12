#!/usr/bin/env sh
set -eu

REPO_ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
ABI_ROOT="$REPO_ROOT/cabi/llb"
STAGING="$REPO_ROOT/cabi/build/rustbundle"
OUTPUT="$REPO_ROOT/cabi/build"

for path in "$ABI_ROOT" "$ABI_ROOT/grpcclient" "$ABI_ROOT/llbbuild" "$ABI_ROOT/sourceresolver" "$ABI_ROOT/imagemetaresolver"; do
    if [ ! -d "$path" ]; then
        printf 'Missing generated C ABI source directory: %s\n' "$path" >&2
        printf 'Run make generate-cabi first.\n' >&2
        exit 1
    fi
done

rm -rf "$STAGING"
mkdir -p "$STAGING" "$OUTPUT"

# A Go c-shared package owns its own copy of package-level state. The four
# separately generated C ABI libraries therefore cannot safely exchange the
# opaque handles stored in cabi/runtime. Compile all four sets of exports into
# one Go package so every Rust crate shares exactly one handle registry.
for file in "$ABI_ROOT"/*.go; do
    [ -f "$file" ] || continue
    name="$(basename "$file")"
    case "$name" in
        json.go) continue ;; # Rust uses the typed ABI, not the TypeScript JSON dispatcher.
    esac
    cp "$file" "$STAGING/$name"
done

for package in grpcclient imagemetaresolver llbbuild sourceresolver; do
    for file in "$ABI_ROOT/$package"/*.go; do
        [ -f "$file" ] || continue
        name="$(basename "$file")"
        case "$name" in
            json.go) continue ;; # Avoid duplicate reflection-dispatch helpers.
            cabi_runtime.go)
                # Keep each package's prefixed free/error/context exports, but
                # only the root package's source file should define main().
                awk '$0 != "func main() {}" { print }' "$file" > "$STAGING/${package}_$name"
                ;;
            *)
                cp "$file" "$STAGING/${package}_$name"
                ;;
        esac
    done
done

go build -buildmode=c-shared -o "$OUTPUT/libllb_bundle.dylib" ./cabi/build/rustbundle

printf 'Built the unified Rust C ABI library: %s/libllb_bundle.dylib\n' "$OUTPUT"

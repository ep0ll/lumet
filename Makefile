BUILDKIT_DIR ?= ../buildkit
LLB_PKG ?= ./client/llb/...
LLB_BASE ?= github.com/moby/buildkit/client/llb

INSTRUCTIONS_PKG ?= ./instructions/...
INSTRUCTIONS_BASE ?= github.com/ep0ll/lumet/instructions

CONTEXT_PKG ?= ./context/...
CONTEXT_BASE ?= github.com/ep0ll/lumet/context

STARLARK_DIR := ./starlark/gen
YAEGI_DIR := ./yaegi/gen
ANT_DIR := ./ant/gen
CABI_DIR := ./cabi
TS_DIR := ./ts/gen

.PHONY: all build test clean tidy vendor \
	generate generate-starlark generate-yaegi generate-ant generate-cabi generate-rust generate-ts \
	generate-llb generate-instructions generate-context

all: build

generate: generate-starlark generate-yaegi generate-ant generate-cabi generate-ts

generate-starlark:
	go run ./cli/starlarkgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(STARLARK_DIR)/llb
	go run ./cli/starlarkgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(STARLARK_DIR)/instructions
	go run ./cli/starlarkgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(STARLARK_DIR)/context

generate-yaegi:
	go run ./cli/yaegigen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(YAEGI_DIR)/llb
	go run ./cli/yaegigen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(YAEGI_DIR)/instructions
	go run ./cli/yaegigen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(YAEGI_DIR)/context

generate-ant:
	go run ./cli/antgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(ANT_DIR)/llb
	go run ./cli/antgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(ANT_DIR)/instructions
	go run ./cli/antgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(ANT_DIR)/context

generate-cabi:
	go run ./cabigen -src $(BUILDKIT_DIR)/client/llb -out $(CABI_DIR)
	go run ./cabigen -src . -pkg $(INSTRUCTIONS_PKG) -out $(CABI_DIR)/instructions
	go run ./cabigen -src . -pkg $(CONTEXT_PKG) -out $(CABI_DIR)/context
	mkdir -p $(CABI_DIR)/build
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb.dylib ./cabi/llb
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_imagemetaresolver.dylib ./cabi/llb/imagemetaresolver
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_llbbuild.dylib ./cabi/llb/llbbuild
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_sourceresolver.dylib ./cabi/llb/sourceresolver

test-rust-llb-parity: generate-cabi
	DYLD_LIBRARY_PATH=$(CURDIR)/$(CABI_DIR)/build LD_LIBRARY_PATH=$(CURDIR)/$(CABI_DIR)/build cargo test --manifest-path rust/Cargo.toml -p llb-examples --test llb_parity --offline

generate-rust: generate-cabi
	cd $(CABI_DIR)/rust && cargo check

generate-ts:
	go run ./cli/tsgen -src $(BUILDKIT_DIR)/client/llb -out $(TS_DIR)
	go run ./cli/tsgen -src . -pkg $(INSTRUCTIONS_PKG) -out $(TS_DIR)/instructions
	go run ./cli/tsgen -src . -pkg $(CONTEXT_PKG) -out $(TS_DIR)/context

generate-llb:
	go run ./cli/starlarkgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(STARLARK_DIR)/llb
	go run ./cli/yaegigen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(YAEGI_DIR)/llb
	go run ./cli/antgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(ANT_DIR)/llb

generate-instructions:
	go run ./cli/starlarkgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(STARLARK_DIR)/instructions
	go run ./cli/yaegigen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(YAEGI_DIR)/instructions
	go run ./cli/antgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(ANT_DIR)/instructions

generate-context:
	go run ./cli/starlarkgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(STARLARK_DIR)/context
	go run ./cli/yaegigen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(YAEGI_DIR)/context
	go run ./cli/antgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(ANT_DIR)/context

build:
	go build ./...

test:
	go test -v ./starlarkrt/... ./starlarkgen/... ./starlark/gen/llb/... ./yaegigen/... ./yaegi/gen/llb/... ./antrt/... ./antgen/... ./ant/gen/llb/...

tidy:
	go mod tidy

vendor:
	go mod vendor

clean:
	rm -rf $(STARLARK_DIR) $(YAEGI_DIR) $(ANT_DIR) $(CABI_DIR)/build $(CABI_DIR)/rust/target $(TS_DIR)

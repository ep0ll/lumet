BUILDKIT_DIR ?= ../buildkit
LLB_PKG ?= ./client/llb/...
LLB_BASE ?= github.com/moby/buildkit/client/llb
GRPCCLIENT_PKG ?= ./...
GRPCCLIENT_DIR ?= $(BUILDKIT_DIR)/frontend/gateway/grpcclient

INSTRUCTIONS_PKG ?= ./instructions/...
INSTRUCTIONS_BASE ?= github.com/dexnore/lumet/instructions

CONTEXT_PKG ?= ./context/...
CONTEXT_BASE ?= github.com/dexnore/lumet/context

CABI_DIR := ./cabi
TS_DIR := ./ts/gen

.PHONY: all build test clean tidy vendor \
	generate generate-cabi generate-cabi-code generate-rust generate-ts

all: build

generate: generate-cabi generate-ts

generate-cabi: generate-cabi-code
	mkdir -p $(CABI_DIR)/build
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb.dylib ./cabi/llb
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_imagemetaresolver.dylib ./cabi/llb/imagemetaresolver
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_llbbuild.dylib ./cabi/llb/llbbuild
	go build -buildmode=c-shared -o $(CABI_DIR)/build/libllb_sourceresolver.dylib ./cabi/llb/sourceresolver

generate-cabi-code:
	go run ./cabigen -src $(BUILDKIT_DIR)/client/llb -out $(CABI_DIR)
	go run ./cabigen -src $(GRPCCLIENT_DIR) -pkg $(GRPCCLIENT_PKG) -out $(CABI_DIR)
	go run ./cabigen -src . -pkg $(INSTRUCTIONS_PKG) -out $(CABI_DIR)/instructions
	go run ./cabigen -src . -pkg $(CONTEXT_PKG) -out $(CABI_DIR)/context

generate-rust: generate-cabi-code
	go run ./cabigen -src $(GRPCCLIENT_DIR) -pkg $(GRPCCLIENT_PKG) -out $(CABI_DIR) -rust-out $(CABI_DIR)
	go run ./cabigen -src $(BUILDKIT_DIR)/client/llb -out $(CABI_DIR) -rust-out $(CABI_DIR)
	./scripts/build-rust-bundle.sh

generate-ts:
	go run ./cli/tsgen -src $(BUILDKIT_DIR)/client/llb -out $(TS_DIR)
	go run ./cli/tsgen -src . -pkg $(INSTRUCTIONS_PKG) -out $(TS_DIR)/instructions
	go run ./cli/tsgen -src . -pkg $(CONTEXT_PKG) -out $(TS_DIR)/context

build:
	go build ./...

test:
	go test -v ./...

tidy:
	go mod tidy

vendor:
	go mod vendor

clean:
	rm -rf $(CABI_DIR)/build $(CABI_DIR)/rust $(TS_DIR)

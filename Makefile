BUILDKIT_DIR ?= ../buildkit
LLB_PKG ?= ./client/llb/...
LLB_BASE ?= github.com/moby/buildkit/client/llb
LLB_OUT ?= ./starlark/gen/llb

.PHONY: all build test generate generate-llb tidy vendor clean

all: build

generate: generate-llb

generate-llb:
	go run ./cli/starlarkgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(LLB_OUT)

build:
	go build ./...

test:
	go test -v ./starlarkrt/... ./starlarkgen/... ./starlark/gen/llb/...

tidy:
	go mod tidy

vendor:
	go mod vendor

clean:
	rm -rf $(LLB_OUT)

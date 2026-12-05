BUILDKIT_DIR ?= ../buildkit
LLB_PKG ?= ./client/llb/...
LLB_BASE ?= github.com/moby/buildkit/client/llb
LLB_OUT ?= ./starlark/gen/llb
YAEGI_OUT ?= ./yaegi/gen/llb
ANT_OUT ?= ./ant/gen/llb

.PHONY: all build test generate generate-llb generate-yaegi generate-ant tidy vendor clean

all: build

generate: generate-llb generate-yaegi generate-ant

generate-llb:
	go run ./cli/starlarkgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(LLB_OUT)

generate-yaegi:
	go run ./cli/yaegigen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(YAEGI_OUT)

generate-ant:
	go run ./cli/antgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(ANT_OUT)

build:
	go build ./...

test:
	go test -v ./starlarkrt/... ./starlarkgen/... ./starlark/gen/llb/... ./yaegigen/... ./yaegi/gen/llb/... ./antrt/... ./antgen/... ./ant/gen/llb/...

tidy:
	go mod tidy

vendor:
	go mod vendor

clean:
	rm -rf $(LLB_OUT) $(YAEGI_OUT) $(ANT_OUT)

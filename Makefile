BUILDKIT_DIR ?= ../buildkit
LLB_PKG ?= ./client/llb/...
LLB_BASE ?= github.com/moby/buildkit/client/llb
LLB_OUT ?= ./starlark/gen/llb
INSTRUCTIONS_PKG ?= ./instructions/...
INSTRUCTIONS_BASE ?= github.com/ep0ll/lumet/instructions
INSTRUCTIONS_OUT ?= ./starlark/gen/instructions
CONTEXT_PKG ?= ./context/...
CONTEXT_BASE ?= github.com/ep0ll/lumet/context
CONTEXT_OUT ?= ./starlark/gen/context
YAEGI_OUT ?= ./yaegi/gen/llb
ANT_OUT ?= ./ant/gen/llb

.PHONY: all build test generate generate-llb generate-instructions generate-context generate-yaegi generate-ant tidy vendor clean

all: build

generate: generate-llb generate-instructions generate-context generate-yaegi generate-ant

generate-llb:
	go run ./cli/starlarkgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(LLB_OUT)

generate-instructions:
	go run ./cli/starlarkgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out $(INSTRUCTIONS_OUT)

generate-context:
	go run ./cli/starlarkgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out $(CONTEXT_OUT)

generate-yaegi:
	go run ./cli/yaegigen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(YAEGI_OUT)

generate-yaegi-instructions:
	go run ./cli/yaegigen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out ./yaegi/gen/instructions

generate-yaegi-context:
	go run ./cli/yaegigen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out ./yaegi/gen/context

generate-ant:
	go run ./cli/antgen -src $(BUILDKIT_DIR) -pkg $(LLB_PKG) -base $(LLB_BASE) -out $(ANT_OUT)

generate-ant-instructions:
	go run ./cli/antgen -src . -pkg $(INSTRUCTIONS_PKG) -base $(INSTRUCTIONS_BASE) -out ./ant/gen/instructions

generate-ant-context:
	go run ./cli/antgen -src . -pkg $(CONTEXT_PKG) -base $(CONTEXT_BASE) -out ./ant/gen/context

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

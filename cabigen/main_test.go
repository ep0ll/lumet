package main

import (
	"go/types"
	"testing"
)

func TestIsErrorType(t *testing.T) {
	if !isErrorType(types.Universe.Lookup("error").Type()) {
		t.Fatal("predeclared error was not recognized")
	}

	pkg := types.NewPackage("example.com/p", "p")
	method := types.NewFunc(0, pkg, "Error", types.NewSignatureType(nil, nil, nil,
		types.NewTuple(),
		types.NewTuple(types.NewVar(0, nil, "", types.Typ[types.String])), false))
	iface := types.NewInterfaceType([]*types.Func{method}, nil)
	iface.Complete()
	custom := types.NewNamed(types.NewTypeName(0, pkg, "MyError", nil), iface, nil)
	if !isErrorType(custom) {
		t.Fatal("named error type was not recognized")
	}
	if isErrorType(types.Typ[types.String]) {
		t.Fatal("string was incorrectly recognized as an error")
	}
}

func TestUniqueImportAliasDisambiguatesPackageNames(t *testing.T) {
	imports := make(map[string]string)
	gatewayPB := "github.com/moby/buildkit/frontend/gateway/pb"
	solverPB := "github.com/moby/buildkit/solver/pb"

	if got := uniqueImportAlias("pb", gatewayPB, imports); got != "pb" {
		t.Fatalf("first alias = %q, want %q", got, "pb")
	}
	if got := uniqueImportAlias("pb", solverPB, imports); got != "solverpb" {
		t.Fatalf("second alias = %q, want %q", got, "solverpb")
	}
	if got := uniqueImportAlias("pb", solverPB, imports); got != "solverpb" {
		t.Fatalf("reused alias = %q, want %q", got, "solverpb")
	}
	if len(imports) != 2 {
		t.Fatalf("got %d imports, want 2: %#v", len(imports), imports)
	}
}

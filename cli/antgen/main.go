package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/ep0ll/lumet/antgen"
)

func main() {
	var (
		srcDir   string
		pattern  string
		basePath string
		outDir   string
	)

	flag.StringVar(&srcDir, "src", "", "source directory containing the Go module")
	flag.StringVar(&pattern, "pkg", "./...", "Go package pattern to convert (supports .../ subpackages)")
	flag.StringVar(&basePath, "base", "", "base Go import path for computing relative output paths")
	flag.StringVar(&outDir, "out", ".", "destination root directory for generated Ant packages")
	flag.Parse()

	files, err := antgen.GenerateTree(antgen.Options{
		SrcDir:         srcDir,
		Pattern:        pattern,
		BaseImportPath: basePath,
		OutDir:         outDir,
		CommandLine:    "antgen -pkg " + pattern,
	})
	if err != nil {
		fmt.Fprintf(os.Stderr, "antgen: %v\n", err)
		os.Exit(1)
	}
	for _, f := range files {
		fmt.Println(f)
	}
}

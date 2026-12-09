package main

import (
	"context"
	"fmt"
	"os"

	"github.com/moby/buildkit/client/llb"
	"google.golang.org/protobuf/proto"
)

func main() {
	if len(os.Args) != 2 {
		panic("usage: reference.go CASE")
	}
	var state llb.State
	switch os.Args[1] {
	case "image-run":
		state = llb.Image("docker.io/library/alpine:latest").
			AddEnv("FOO", "bar").
			Run(llb.Shlex("echo hello")).Root()
	case "file-copy":
		src := llb.Image("docker.io/library/alpine:latest").Run(llb.Shlex("echo source")).Root()
		dst := llb.Image("docker.io/library/alpine:latest")
		state = dst.File(llb.Copy(src, "/etc", "/copied"))
	case "mount":
		src := llb.Image("docker.io/library/alpine:latest").Run(llb.Shlex("echo source")).Root()
		exec := llb.Image("docker.io/library/alpine:latest").Run(llb.Shlex("ls -la /src"))
		_ = exec.AddMount("/src", src)
		state = exec.AddMount("/out", llb.Scratch())
	case "merge":
		left := llb.Image("docker.io/library/alpine:latest").Dir("/left")
		right := llb.Image("docker.io/library/alpine:latest").Dir("/right")
		state = llb.Merge([]llb.State{left, right})
	default:
		panic(fmt.Sprintf("unknown case %q", os.Args[1]))
	}
	definition, err := state.Marshal(context.Background(), llb.LinuxAmd64)
	if err != nil {
		panic(err)
	}
	data, err := proto.MarshalOptions{Deterministic: true}.Marshal(definition.ToPB())
	if err != nil {
		panic(err)
	}
	if _, err := os.Stdout.Write(data); err != nil {
		panic(err)
	}
}

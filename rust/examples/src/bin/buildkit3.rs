use llb::{Result, State};
use llb_examples::{copy_all, go_build_base, install_prefix, marshal_to_stdout};

fn go_repo(base: &State, repo: &str, source: &State, command: &str) -> Result<State> {
    let dir = format!("/go/src/{repo}");
    let exec = base.dir(&dir)?.run(&[llb::shlex(command)?])?;
    let _ = exec.add_mount(&dir, source, &[])?;
    exec.add_mount("/out", &llb::scratch()?, &[])
}

fn component(base: &State, repo: &str, source: &State, command: &str) -> Result<State> {
    go_repo(base, repo, source, command)
}

fn buildkit() -> Result<State> {
    let base = go_build_base("libseccomp-dev")?;
    let buildkit_src = llb::git("github.com/moby/buildkit", "master", &[])?;
    let buildkitd = go_repo(
        &base,
        "github.com/moby/buildkit",
        &buildkit_src,
        "go build -o /out/buildkitd ./cmd/buildkitd",
    )?;
    let buildctl = go_repo(
        &base,
        "github.com/moby/buildkit",
        &buildkit_src,
        "go build -o /out/buildctl ./cmd/buildctl",
    )?;
    let runc_src = llb::git("github.com/opencontainers/runc", "v1.1.7", &[])?;
    let runc = component(
        &base,
        "github.com/opencontainers/runc",
        &runc_src,
        "go build -o /out/runc ./",
    )?;
    let containerd_src = llb::git("github.com/containerd/containerd/v2/client", "v1.7.2", &[])?;
    let containerd = component(
        &base,
        "github.com/containerd/containerd/v2/client",
        &containerd_src,
        "go build -o /out/containerd ./cmd/containerd",
    )?;
    let result = llb::scratch()?;
    let result = copy_all(&buildctl, &result, "/")?;
    let result = copy_all(&buildkitd, &result, "/")?;
    let result = copy_all(&runc, &result, "/")?;
    let result = copy_all(&containerd, &result, "/")?;
    install_prefix(&result, "/")
}

fn main() -> Result<()> {
    marshal_to_stdout(&buildkit()?, true)
}

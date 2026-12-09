use llb::{Result, State};
use llb_examples::{go_build_base, install_prefix, marshal_to_stdout};

fn build_component(base: &State, repo: &str, source: &State, command: &str) -> Result<State> {
    let dir = format!("/go/src/{repo}");
    let exec = base.dir(&dir)?.run(&[llb::shlex(command)?])?;
    let _ = exec.add_mount(&dir, source, &[])?;
    exec.add_mount("/out", &llb::scratch()?, &[])
}

fn buildkit(prefix: &str) -> Result<State> {
    let base = go_build_base("libseccomp-dev")?;
    let src = llb::git("github.com/moby/buildkit", "master", &[])?;
    let buildkitd = build_component(
        &base,
        "github.com/moby/buildkit",
        &src,
        "go build -o /out/buildkitd ./cmd/buildkitd",
    )?;
    let buildctl = build_component(
        &base,
        "github.com/moby/buildkit",
        &src,
        "go build -o /out/buildctl ./cmd/buildctl",
    )?;
    let runc_src = llb::git("github.com/opencontainers/runc", "v1.1.7", &[])?;
    let runc = build_component(
        &base,
        "github.com/opencontainers/runc",
        &runc_src,
        "go build -o /out/runc ./",
    )?;
    let containerd_src = llb::git("github.com/containerd/containerd/v2/client", "v1.7.2", &[])?;
    let containerd = build_component(
        &base,
        "github.com/containerd/containerd/v2/client",
        &containerd_src,
        "go build -o /out/containerd ./cmd/containerd",
    )?;
    let buildkitd = install_prefix(&buildkitd, prefix)?;
    let buildctl = install_prefix(&buildctl, prefix)?;
    let runc = install_prefix(&runc, prefix)?;
    let containerd = install_prefix(&containerd, prefix)?;
    llb::merge(&[buildctl, buildkitd, runc, containerd], &[])
}

fn main() -> Result<()> {
    marshal_to_stdout(&buildkit("/usr/local/bin")?, false)
}

use llb::{Result, State};
use llb_examples::{copy_via_cp, go_build_base, image, marshal_to_stdout, run};

fn go_repo(base: &State, repo: &str, reference: &str, command: &str) -> Result<State> {
    let source = llb::git(repo, reference, &[])?;
    let dir = format!("/go/src/{repo}");
    let state = base.dir(&dir)?;
    let exec = state.run(&[llb::shlex(command)?])?;
    let _ = exec.add_mount(&dir, &source, &[])?;
    exec.add_mount(&(dir.clone() + "/bin"), &llb::scratch()?, &[])
}

fn containerd(base: &State) -> Result<State> {
    go_repo(
        base,
        "github.com/containerd/containerd/v2/client",
        "v1.7.2",
        "make bin/containerd",
    )
}

fn buildkit() -> Result<State> {
    let base = go_build_base("libseccomp-dev")?;
    let buildkitd = go_repo(
        &base,
        "github.com/moby/buildkit",
        "master",
        "go build -o ./bin/buildkitd ./cmd/buildkitd",
    )?;
    let buildctl = go_repo(
        &base,
        "github.com/moby/buildkit",
        "master",
        "go build -o ./bin/buildctl ./cmd/buildctl",
    )?;
    let runc = go_repo(
        &base,
        "github.com/opencontainers/runc",
        "v1.1.7",
        "go build -o ./bin/runc ./",
    )?;
    let mut result = image("docker.io/library/alpine:latest")?;
    result = copy_via_cp(
        &buildctl,
        "/go/src/github.com/moby/buildkit/bin",
        &result,
        "/bin/",
    )?;
    result = copy_via_cp(
        &buildkitd,
        "/go/src/github.com/moby/buildkit/bin",
        &result,
        "/bin/",
    )?;
    result = copy_via_cp(
        &runc,
        "/go/src/github.com/opencontainers/runc/bin",
        &result,
        "/bin/",
    )?;
    copy_via_cp(
        &containerd(&base)?,
        "/go/src/github.com/containerd/containerd/v2/client/bin",
        &result,
        "/bin/",
    )
}

fn main() -> Result<()> {
    marshal_to_stdout(&run(&buildkit()?, "ls -l /bin")?, true)
}

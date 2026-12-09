use llb::{Result, State};
use llb_examples::{copy_via_cp, go_build_base, image, marshal_to_stdout, run};

fn from_git(repo: &str, reference: &str) -> Result<State> {
    let base = image("docker.io/library/alpine:latest")?;
    let base = run(&base, "apk add --no-cache git")?;
    let base = run(
        &base,
        &format!("git clone https://{repo}.git /go/src/{repo}"),
    )?;
    let base = base.dir(&format!("/go/src/{repo}"))?;
    run(&base, &format!("git checkout -q {reference}"))
}

fn go_repo(base: &State, repo: &str, source: &State, command: &str) -> Result<State> {
    let state = base.dir(&format!("/go/src/{repo}"))?;
    let exec = state.run(&[llb::shlex(command)?])?;
    let _ = exec.add_mount(&format!("/go/src/{repo}"), source, &[])?;
    exec.add_mount("/out", &llb::scratch()?, &[])
}

fn containerd(base: &State) -> Result<State> {
    let source = from_git("github.com/containerd/containerd/v2/client", "v1.7.2")?;
    go_repo(
        base,
        "github.com/containerd/containerd/v2/client",
        &source,
        "make bin/containerd",
    )
}

fn buildkit() -> Result<State> {
    let base = go_build_base("libseccomp-dev")?;
    let buildkit = from_git("github.com/moby/buildkit", "master")?;
    let buildkitd = go_repo(
        &base,
        "github.com/moby/buildkit",
        &buildkit,
        "go build -o /out/buildkitd ./cmd/buildkitd",
    )?;
    let buildctl = go_repo(
        &base,
        "github.com/moby/buildkit",
        &buildkit,
        "go build -o /out/buildctl ./cmd/buildctl",
    )?;
    let runc = go_repo(
        &base,
        "github.com/opencontainers/runc",
        &from_git("github.com/opencontainers/runc", "v1.1.7")?,
        "go build -o /out/runc ./",
    )?;
    let mut result = image("docker.io/library/alpine:latest")?;
    result = copy_via_cp(&buildctl, "/out/buildctl", &result, "/bin/")?;
    result = copy_via_cp(&buildkitd, "/out/buildkitd", &result, "/bin/")?;
    result = copy_via_cp(&runc, "/out/runc", &result, "/bin/")?;
    copy_via_cp(&containerd(&base)?, "/out/containerd", &result, "/bin/")
}

fn main() -> Result<()> {
    marshal_to_stdout(&run(&buildkit()?, "ls -l /bin")?, true)
}

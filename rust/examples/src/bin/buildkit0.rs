use llb::{Result, State};
use llb_examples::{copy_via_cp, go_build_base, image, marshal_to_stdout, run};

fn runc(version: &str) -> Result<State> {
    let base = go_build_base("libseccomp-dev")?;
    let state = run(&base, "git clone https://github.com/opencontainers/runc.git /go/src/github.com/opencontainers/runc")?;
    let state = state.dir("/go/src/github.com/opencontainers/runc")?;
    let state = run(&state, &format!("git checkout -q {version}"))?;
    run(&state, "go build -o /usr/bin/runc ./")
}

fn containerd(version: &str) -> Result<State> {
    let base = go_build_base("libseccomp-dev btrfs-progs-dev")?;
    let state = run(&base, "git clone https://github.com/containerd/containerd.git /go/src/github.com/containerd/containerd")?;
    let state = state.dir("/go/src/github.com/containerd/containerd")?;
    let state = run(&state, &format!("git checkout -q {version}"))?;
    run(&state, "make bin/containerd")
}

fn buildkit(with_containerd: bool, containerd_version: &str, runc_version: &str) -> Result<State> {
    let src = run(
        &go_build_base("libseccomp-dev")?,
        "git clone https://github.com/moby/buildkit.git /go/src/github.com/moby/buildkit",
    )?
    .dir("/go/src/github.com/moby/buildkit")?;
    let buildkitd = run(&src, "go build -o /bin/buildkitd ./cmd/buildkitd")?;
    let buildctl = run(&src, "go build -o /bin/buildctl ./cmd/buildctl")?;
    let mut result = image("docker.io/library/alpine:latest")?;
    result = copy_via_cp(&buildctl, "/bin/buildctl", &result, "/bin/")?;
    result = copy_via_cp(&runc(runc_version)?, "/usr/bin/runc", &result, "/bin/")?;
    result = copy_via_cp(&buildkitd, "/bin/buildkitd", &result, "/bin/")?;
    if with_containerd {
        result = copy_via_cp(
            &containerd(containerd_version)?,
            "/go/src/github.com/containerd/containerd/bin/containerd",
            &result,
            "/bin/",
        )?;
    }
    Ok(result)
}

fn main() -> Result<()> {
    let state = buildkit(true, "v1.7.2", "v1.1.7")?;
    let state = run(&state, "ls -l /bin")?;
    marshal_to_stdout(&state, true)
}

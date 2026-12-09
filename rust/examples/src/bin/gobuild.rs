use llb::{Result, State};
use llb_examples::{copy_all, image, marshal_to_stdout};

fn build_exe(
    source: State,
    mount_path: &str,
    package: &str,
    tags: &str,
    cgo: bool,
) -> Result<State> {
    let base = image("docker.io/library/golang:1.27-alpine")?;
    let base = base.add_env("CGO_ENABLED", if cgo { "1" } else { "0" })?;
    let base = base.dir(mount_path)?;
    let command = format!("go build {tags} -o /out/app {package}");
    let exec = base.run(&[llb::shlex(&command)?])?;
    let _ = exec.add_mount(mount_path, &source, &[])?;
    exec.add_mount("/out", &llb::scratch()?, &[])
}

fn main() -> Result<()> {
    let source = llb::local("src", &[])?;
    let buildctl = build_exe(
        source.clone(),
        "/go/src/github.com/moby/buildkit",
        "github.com/moby/buildkit/cmd/buildctl",
        "",
        false,
    )?;
    let buildkitd = build_exe(
        source,
        "/go/src/github.com/moby/buildkit",
        "github.com/moby/buildkit/cmd/buildkitd",
        "",
        false,
    )?;
    let result = llb::scratch()?;
    let result = copy_all(&buildctl, &result, "/")?;
    let result = copy_all(&buildkitd, &result, "/")?;
    marshal_to_stdout(&result, true)
}

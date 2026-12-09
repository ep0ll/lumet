use llb::Result;
use llb_examples::{go_build_base, image, marshal_to_stdout, run};

fn main() -> Result<()> {
    let url = "https://gist.githubusercontent.com/tonistiigi/03b4049f8cc3de059bd2a1a1d8643714/raw/b5960995d570d8c6d94db527e805edc6d5854268/buildprs.go";
    let state = run(&go_build_base("")?, "apk add --no-cache curl")?;
    let state = run(&state, &format!("curl -o /buildprs.go \"{url}\""))?;
    let state = run(
        &state,
        "sh -c \"go run /buildprs.go > /out/buildkit.llb.definition\"",
    )?;
    let exec = state.run(&[llb::shlex("true")?])?;
    let _ = exec.add_mount(
        "/go/src/github.com/moby/buildkit",
        &llb::git("github.com/moby/buildkit", "master", &[])?,
        &[],
    )?;
    let output = exec.add_mount("/out", &llb::scratch()?, &[])?;
    let built = output.with(&[llbbuild::build(&[])?])?;
    let result = image("docker.io/library/alpine:latest")?;
    let result = result.run(&[
        llb::shlex("ls -l /out")?,
        llb::add_mount("/out", &built, &[])?,
    ])?;
    marshal_to_stdout(&result.root()?, true)
}

use llb::{Error, Result, State};
use prost::Message;
use solver::proto::pb;
use std::path::PathBuf;
use std::process::Command;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn go_output(case: &str) -> Vec<u8> {
    let root = repository_root();
    let output = Command::new("go")
        .args(["run", "./rust/examples/testdata/reference.go", case])
        .current_dir(&root)
        .output()
        .expect("go must be installed for ABI parity tests");
    assert!(
        output.status.success(),
        "Go reference failed for {case}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn rust_output(state: State) -> Result<Vec<u8>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error(e.to_string()))?;
    let definition = runtime.block_on(state.marshal(&[llb::linux_amd64()?]))?;
    runtime.block_on(definition.to_bytes())
}

fn rust_case(case: &str) -> Result<State> {
    match case {
        "image-run" => {
            let image = llb::image("docker.io/library/alpine:latest", &[])?;
            let image = image.add_env("FOO", "bar")?;
            Ok(image.run(&[llb::shlex("echo hello")?])?.root()?)
        }
        "file-copy" => {
            let src = llb::image("docker.io/library/alpine:latest", &[])?;
            let src = src.run(&[llb::shlex("echo source")?])?.root()?;
            let dst = llb::image("docker.io/library/alpine:latest", &[])?;
            let action = llb::copy(&src, "/etc", "/copied", &[])?;
            dst.file(&action, &[])
        }
        "mount" => {
            let src = llb::image("docker.io/library/alpine:latest", &[])?;
            let src = src.run(&[llb::shlex("echo source")?])?.root()?;
            let dst = llb::image("docker.io/library/alpine:latest", &[])?;
            let exec = dst.run(&[llb::shlex("ls -la /src")?])?;
            let _ = exec.add_mount("/src", &src, &[])?;
            exec.add_mount("/out", &llb::scratch()?, &[])
        }
        "merge" => {
            let left = llb::image("docker.io/library/alpine:latest", &[])?.dir("/left")?;
            let right = llb::image("docker.io/library/alpine:latest", &[])?.dir("/right")?;
            llb::merge(&[left, right], &[])
        }
        other => Err(Error(format!("unknown case {other}"))),
    }
}

fn assert_case(case: &str) {
    let rust = rust_output(rust_case(case).expect("Rust graph construction failed"))
        .expect("Rust marshal failed");
    let go = go_output(case);
    let rust_definition =
        pb::Definition::decode(rust.as_slice()).expect("Rust protobuf must decode");
    let go_definition = pb::Definition::decode(go.as_slice()).expect("Go protobuf must decode");
    assert_eq!(
        rust_definition, go_definition,
        "decoded LLB differs for {case}"
    );
    if rust != go {
        let first_difference = rust
            .iter()
            .zip(&go)
            .position(|(left, right)| left != right)
            .unwrap_or(rust.len().min(go.len()));
        panic!(
            "serialized LLB differs for {case}: rust_len={}, go_len={}, first_difference={first_difference}",
            rust.len(),
            go.len()
        );
    }
}

#[test]
fn image_run_matches_go() {
    assert_case("image-run");
}

#[test]
fn file_copy_matches_go() {
    assert_case("file-copy");
}

#[test]
fn mount_matches_go() {
    assert_case("mount");
}

#[test]
fn merge_matches_go() {
    assert_case("merge");
}

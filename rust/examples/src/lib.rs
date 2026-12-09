use llb::{ConstraintsOpt, Error, Result, RunOption, State};
use prost::Message;
use std::io::{self, Write};

pub const GO_PATH: &str = "/go";
pub const BUILDROOT: &str = "/go/src";

pub fn image(name: &str) -> Result<State> {
    llb::image(name, &[])
}

pub fn run(state: &State, command: &str) -> Result<State> {
    let option = llb::shlex(command)?;
    Ok(state.run(&[option])?.root()?)
}

pub fn run_with(state: &State, command: &str, options: &[RunOption]) -> Result<State> {
    let command = llb::shlex(command)?;
    let mut all = Vec::with_capacity(options.len() + 1);
    all.push(command);
    all.extend_from_slice(options);
    Ok(state.run(&all)?.root()?)
}

pub fn go_build_base(extra_packages: &str) -> Result<State> {
    let state = image("docker.io/library/golang:1.27-alpine")?
        .add_env(
            "PATH",
            "/usr/local/go/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
        )?
        .add_env("GOPATH", GO_PATH)?;
    run(
        &state,
        &format!("apk add --no-cache g++ linux-headers {extra_packages} make"),
    )
}

pub fn git(repo: &str, reference: &str, options: &[llb::GitOption]) -> Result<State> {
    llb::git(repo, reference, options)
}

pub fn local(name: &str) -> Result<State> {
    llb::local(name, &[])
}

pub fn copy(src: &State, src_path: &str, dest: &State, dest_path: &str) -> Result<State> {
    let action = llb::copy(src, src_path, dest_path, &[])?;
    dest.file(&action, &[])
}

pub fn copy_all(src: &State, dest: &State, dest_path: &str) -> Result<State> {
    copy(src, "/.", dest, dest_path)
}

pub fn copy_via_cp(src: &State, src_path: &str, dest: &State, dest_path: &str) -> Result<State> {
    let cp_image = image("docker.io/library/alpine:latest")?;
    let exec = cp_image.run(&[llb::shlex(&format!(
        "cp -a /src{src_path} /dest{dest_path}"
    ))?])?;
    let _ = exec.add_mount("/src", src, &[])?;
    exec.add_mount("/dest", dest, &[])
}

pub fn marshal_to_stdout(state: &State, platform: bool) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error(e.to_string()))?;
    let constraints = if platform {
        vec![llb::linux_amd64()?]
    } else {
        Vec::new()
    };
    let definition = runtime.block_on(state.marshal(&constraints))?;
    let protobuf = runtime.block_on(definition.to_pb())?.encode_to_vec();
    io::stdout()
        .write_all(&protobuf)
        .map_err(|e| Error(e.to_string()))
}

pub fn marshal_to_stdout_with(options: &[ConstraintsOpt], state: &State) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error(e.to_string()))?;
    let definition = runtime.block_on(state.marshal(options))?;
    let protobuf = runtime.block_on(definition.to_pb())?.encode_to_vec();
    io::stdout()
        .write_all(&protobuf)
        .map_err(|e| Error(e.to_string()))
}

pub fn install_prefix(state: &State, prefix: &str) -> Result<State> {
    let prefix = std::path::Path::new(prefix).to_string_lossy();
    if prefix == "/" {
        return Ok(state.clone());
    }
    let scratch = llb::scratch()?;
    copy(state, "/", &scratch, &prefix)
}

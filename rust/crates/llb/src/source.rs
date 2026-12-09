//! source.go: `SourceOp` and image / git / local / http / oci-layout sources and their options.
use sys::source as s;

use crate::state::{Constraints, State};
use crate::support::*;

handle_types!(
    SourceOp,
    ImageOption,
    ImageBlobOption,
    GitOption,
    LocalOption,
    HttpOption,
    OciLayoutOption
);

/// `attrs` is a Go `map[string]string` handle.
pub fn new_source(id: &str, attrs: &Raw, c_: &Constraints) -> Result<SourceOp> {
    let i = c(id)?;
    SourceOp::wrap(unsafe { s::llb_NewSource(cp(&i), attrs.id(), c_.id()) })
}
vertex_impl!(
    SourceOp,
    s::llb_SourceOp_Output,
    s::llb_SourceOp_Inputs,
    s::llb_SourceOp_Validate,
    s::llb_SourceOp_Marshal
);

pub fn scratch() -> Result<State> {
    State::wrap(unsafe { s::llb_Scratch() })
}
pub fn image(r: &str, opts: &[ImageOption]) -> Result<State> {
    let s_ = c(r)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_Image(cp(&s_), p, n) })
}
pub fn image_blob(r: &str, opts: &[ImageBlobOption]) -> Result<State> {
    let s_ = c(r)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_ImageBlob(cp(&s_), p, n) })
}
pub fn oci_layout(r: &str, opts: &[OciLayoutOption]) -> Result<State> {
    let s_ = c(r)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_OCILayout(cp(&s_), p, n) })
}
pub fn oci_layout_blob(r: &str, opts: &[ImageBlobOption]) -> Result<State> {
    let s_ = c(r)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_OCILayoutBlob(cp(&s_), p, n) })
}
pub fn git(url: &str, fragment: &str, opts: &[GitOption]) -> Result<State> {
    let (u, f) = (c(url)?, c(fragment)?);
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_Git(cp(&u), cp(&f), p, n) })
}
pub fn local(name: &str, opts: &[LocalOption]) -> Result<State> {
    let s_ = c(name)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_Local(cp(&s_), p, n) })
}
pub fn http(url: &str, opts: &[HttpOption]) -> Result<State> {
    let s_ = c(url)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { s::llb_HTTP(cp(&s_), p, n) })
}

// ---- image ----
const_opt!(
    mark_image_internal,
    ImageOption,
    s::llb_Get_MarkImageInternal
);
#[derive(Clone, Copy, Debug)]
pub enum ResolveMode {
    Default,
    ForcePull,
    PreferLocal,
}
impl ResolveMode {
    /// Raw Go `ResolveMode` value (an ImageOption handle needs a Go-side constructor).
    pub fn raw(self) -> i64 {
        unsafe {
            match self {
                ResolveMode::Default => s::llb_Get_ResolveModeDefault(),
                ResolveMode::ForcePull => s::llb_Get_ResolveModeForcePull(),
                ResolveMode::PreferLocal => s::llb_Get_ResolveModePreferLocal(),
            }
        }
    }
}
str2_opt!(
    image_blob_oci_store,
    ImageBlobOption,
    s::llb_ImageBlobOCIStore
);
// ---- git ----
str_opt!(git_ref, GitOption, s::llb_GitRef);
str_opt!(git_sub_dir, GitOption, s::llb_GitSubDir);
str_opt!(git_checksum, GitOption, s::llb_GitChecksum);
str_opt!(git_mtime, GitOption, s::llb_GitMTime);
str_opt!(auth_token_secret, GitOption, s::llb_AuthTokenSecret);
str_opt!(known_ssh_hosts, GitOption, s::llb_KnownSSHHosts);
str_opt!(mount_ssh_sock, GitOption, s::llb_MountSSHSock);
const_opt!(keep_git_dir, GitOption, s::llb_KeepGitDir);
const_opt!(git_skip_submodules, GitOption, s::llb_GitSkipSubmodules);
const_opt!(git_mtime_commit, GitOption, s::llb_GitMTimeCommit);
const_opt!(git_fetch_by_commit, GitOption, s::llb_GitFetchByCommit);
const_opt!(git_checkout_bundle, GitOption, s::llb_GitCheckoutBundle);
bool_opt!(git_advice, GitOption, s::llb_GitAdvice);
bool_opt!(git_debug_commands, GitOption, s::llb_GitDebugCommands);
// ---- local ----
str_opt!(session_id, LocalOption, s::llb_SessionID);
str_opt!(shared_key_hint, LocalOption, s::llb_SharedKeyHint);
strs_opt!(include_patterns, LocalOption, s::llb_IncludePatterns);
strs_opt!(exclude_patterns, LocalOption, s::llb_ExcludePatterns);
strs_opt!(follow_paths, LocalOption, s::llb_FollowPaths);
strs_opt!(
    metadata_only_transfer,
    LocalOption,
    s::llb_MetadataOnlyTransfer
);
// ---- http ----
str_opt!(http_checksum, HttpOption, s::llb_Checksum);
str_opt!(http_filename, HttpOption, s::llb_Filename);
str_opt!(auth_header_secret, HttpOption, s::llb_AuthHeaderSecret);
pub fn http_chown(uid: i64, gid: i64) -> Result<HttpOption> {
    HttpOption::wrap(unsafe { s::llb_Chown(uid, gid) })
}
pub fn http_chmod(perm: u64) -> Result<HttpOption> {
    HttpOption::wrap(unsafe { s::llb_Chmod(perm) })
}
// ---- oci layout ----
str2_opt!(oci_store, OciLayoutOption, s::llb_OCIStore);
i64_opt!(oci_layer_limit, OciLayoutOption, s::llb_OCILayerLimit);
str_opt!(oci_checksum, OciLayoutOption, s::llb_OCIChecksum);

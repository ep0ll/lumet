//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Get_DiffMetadata() -> *mut c_char;
    pub fn llb_Get_DiffNone() -> *mut c_char;
    pub fn llb_Get_GitAuthHeaderKey() -> u64;
    pub fn llb_Get_GitAuthTokenKey() -> u64;
    pub fn llb_Get_MarkImageInternal() -> u64;
    pub fn llb_Get_ResolveModeDefault() -> i64;
    pub fn llb_Get_ResolveModeForcePull() -> i64;
    pub fn llb_Get_ResolveModePreferLocal() -> i64;
    pub fn llb_AuthHeaderSecret(secretName: *mut c_char) -> u64;
    pub fn llb_AuthOption_SetGitOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_AuthOption_SetHTTPOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_AuthTokenSecret(v: *mut c_char) -> u64;
    pub fn llb_Checksum(dgst: *mut c_char) -> u64;
    pub fn llb_Chmod(perm: u64) -> u64;
    pub fn llb_Chown(uid: i64, gid: i64) -> u64;
    pub fn llb_Differ(t: *mut c_char, required: bool) -> u64;
    pub fn llb_ExcludePatterns(p: u64) -> u64;
    pub fn llb_FileInfoOption_SetHTTPOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_FileInfoOption_SetImageBlobOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Filename(name: *mut c_char) -> u64;
    pub fn llb_FollowPaths(p: u64) -> u64;
    pub fn llb_Git(url: *mut c_char, fragment: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_GitAdvice(enabled: bool) -> u64;
    pub fn llb_GitBundleOCIStore(sessionID: *mut c_char, storeID: *mut c_char) -> u64;
    pub fn llb_GitBundleOption_SetGitBundleOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_GitBundleURL(locator: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_GitCheckoutBundle() -> u64;
    pub fn llb_GitChecksum(v: *mut c_char) -> u64;
    pub fn llb_GitDebugCommands(enabled: bool) -> u64;
    pub fn llb_GitFetchByCommit() -> u64;
    pub fn llb_GitMTime(v: *mut c_char) -> u64;
    pub fn llb_GitMTimeCommit() -> u64;
    pub fn llb_GitOption_SetGitOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_GitRef(v: *mut c_char) -> u64;
    pub fn llb_GitSkipSubmodules() -> u64;
    pub fn llb_GitSubDir(v: *mut c_char) -> u64;
    pub fn llb_HTTP(url: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_HTTPOption_SetHTTPOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Header(header: u64) -> u64;
    pub fn llb_Image(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_ImageBlob(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_ImageBlobOCIStore(sessionID: *mut c_char, storeID: *mut c_char) -> u64;
    pub fn llb_ImageBlobOption_SetImageBlobOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ImageOption_SetImageOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_IncludePatterns(p: u64) -> u64;
    pub fn llb_KeepGitDir() -> u64;
    pub fn llb_KnownSSHHosts(key: *mut c_char) -> u64;
    pub fn llb_Local(name: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_LocalOption_SetLocalOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_MetadataOnlyTransfer(exceptions: u64) -> u64;
    pub fn llb_MountSSHSock(sshID: *mut c_char) -> u64;
    pub fn llb_NewSource(id: *mut c_char, attrs: u64, c: u64) -> u64;
    pub fn llb_OCIChecksum(dgst: *mut c_char) -> u64;
    pub fn llb_OCILayerLimit(limit: i64) -> u64;
    pub fn llb_OCILayout(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_OCILayoutBlob(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_OCILayoutOption_SetOCILayoutOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_OCIStore(sessionID: *mut c_char, storeID: *mut c_char) -> u64;
    pub fn llb_ResolveMode_SetImageOption(self_: u64, ii: u64) -> u64;
    pub fn llb_ResolveMode_String(self_: u64) -> *mut c_char;
    pub fn llb_Scratch() -> u64;
    pub fn llb_SessionID(id: *mut c_char) -> u64;
    pub fn llb_SharedKeyHint(h: *mut c_char) -> u64;
    pub fn llb_SourceOp_Inputs(self_: u64) -> u64;
    pub fn llb_SourceOp_Marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_SourceOp_Output(self_: u64) -> u64;
    pub fn llb_SourceOp_Validate(self_: u64, ctx: u64, c: u64, outErr: *mut u64) -> u64;
    pub fn llb_VerifyPGPSignature(info: u64) -> u64;
}

/// Rust façade for `llb_Get_DiffMetadata`.
pub fn get_diff_metadata() -> *mut c_char { unsafe { llb_Get_DiffMetadata() } }

/// Rust façade for `llb_Get_DiffNone`.
pub fn get_diff_none() -> *mut c_char { unsafe { llb_Get_DiffNone() } }

/// Rust façade for `llb_Get_GitAuthHeaderKey`.
pub fn get_git_auth_header_key() -> u64 { unsafe { llb_Get_GitAuthHeaderKey() } }

/// Rust façade for `llb_Get_GitAuthTokenKey`.
pub fn get_git_auth_token_key() -> u64 { unsafe { llb_Get_GitAuthTokenKey() } }

/// Rust façade for `llb_Get_MarkImageInternal`.
pub fn get_mark_image_internal() -> u64 { unsafe { llb_Get_MarkImageInternal() } }

/// Rust façade for `llb_Get_ResolveModeDefault`.
pub fn get_resolve_mode_default() -> i64 { unsafe { llb_Get_ResolveModeDefault() } }

/// Rust façade for `llb_Get_ResolveModeForcePull`.
pub fn get_resolve_mode_force_pull() -> i64 { unsafe { llb_Get_ResolveModeForcePull() } }

/// Rust façade for `llb_Get_ResolveModePreferLocal`.
pub fn get_resolve_mode_prefer_local() -> i64 { unsafe { llb_Get_ResolveModePreferLocal() } }

/// Rust façade for `llb_AuthHeaderSecret`.
pub fn auth_header_secret(secretName: *mut c_char) -> u64 { unsafe { llb_AuthHeaderSecret(secretName) } }

/// Rust façade for `llb_AuthOption_SetGitOption`.
pub fn auth_option_set_git_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_AuthOption_SetGitOption(self_, arg0) } }

/// Rust façade for `llb_AuthOption_SetHTTPOption`.
pub fn auth_option_set_h_t_t_p_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_AuthOption_SetHTTPOption(self_, arg0) } }

/// Rust façade for `llb_AuthTokenSecret`.
pub fn auth_token_secret(v: *mut c_char) -> u64 { unsafe { llb_AuthTokenSecret(v) } }

/// Rust façade for `llb_Checksum`.
pub fn checksum(dgst: *mut c_char) -> u64 { unsafe { llb_Checksum(dgst) } }

/// Rust façade for `llb_Chmod`.
pub fn chmod(perm: u64) -> u64 { unsafe { llb_Chmod(perm) } }

/// Rust façade for `llb_Chown`.
pub fn chown(uid: i64, gid: i64) -> u64 { unsafe { llb_Chown(uid, gid) } }

/// Rust façade for `llb_Differ`.
pub fn differ(t: *mut c_char, required: bool) -> u64 { unsafe { llb_Differ(t, required) } }

/// Rust façade for `llb_ExcludePatterns`.
pub fn exclude_patterns(p: u64) -> u64 { unsafe { llb_ExcludePatterns(p) } }

/// Rust façade for `llb_FileInfoOption_SetHTTPOption`.
pub fn file_info_option_set_h_t_t_p_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_FileInfoOption_SetHTTPOption(self_, arg0) } }

/// Rust façade for `llb_FileInfoOption_SetImageBlobOption`.
pub fn file_info_option_set_image_blob_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_FileInfoOption_SetImageBlobOption(self_, arg0) } }

/// Rust façade for `llb_Filename`.
pub fn filename(name: *mut c_char) -> u64 { unsafe { llb_Filename(name) } }

/// Rust façade for `llb_FollowPaths`.
pub fn follow_paths(p: u64) -> u64 { unsafe { llb_FollowPaths(p) } }

/// Rust façade for `llb_Git`.
pub fn git(url: *mut c_char, fragment: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Git(url, fragment, opts, optsLen) } }

/// Rust façade for `llb_GitAdvice`.
pub fn git_advice(enabled: bool) -> u64 { unsafe { llb_GitAdvice(enabled) } }

/// Rust façade for `llb_GitBundleOCIStore`.
pub fn git_bundle_o_c_i_store(sessionID: *mut c_char, storeID: *mut c_char) -> u64 { unsafe { llb_GitBundleOCIStore(sessionID, storeID) } }

/// Rust façade for `llb_GitBundleOption_SetGitBundleOption`.
pub fn git_bundle_option_set_git_bundle_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_GitBundleOption_SetGitBundleOption(self_, arg0) } }

/// Rust façade for `llb_GitBundleURL`.
pub fn git_bundle_u_r_l(locator: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_GitBundleURL(locator, opts, optsLen) } }

/// Rust façade for `llb_GitCheckoutBundle`.
pub fn git_checkout_bundle() -> u64 { unsafe { llb_GitCheckoutBundle() } }

/// Rust façade for `llb_GitChecksum`.
pub fn git_checksum(v: *mut c_char) -> u64 { unsafe { llb_GitChecksum(v) } }

/// Rust façade for `llb_GitDebugCommands`.
pub fn git_debug_commands(enabled: bool) -> u64 { unsafe { llb_GitDebugCommands(enabled) } }

/// Rust façade for `llb_GitFetchByCommit`.
pub fn git_fetch_by_commit() -> u64 { unsafe { llb_GitFetchByCommit() } }

/// Rust façade for `llb_GitMTime`.
pub fn git_m_time(v: *mut c_char) -> u64 { unsafe { llb_GitMTime(v) } }

/// Rust façade for `llb_GitMTimeCommit`.
pub fn git_m_time_commit() -> u64 { unsafe { llb_GitMTimeCommit() } }

/// Rust façade for `llb_GitOption_SetGitOption`.
pub fn git_option_set_git_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_GitOption_SetGitOption(self_, arg0) } }

/// Rust façade for `llb_GitRef`.
pub fn git_ref(v: *mut c_char) -> u64 { unsafe { llb_GitRef(v) } }

/// Rust façade for `llb_GitSkipSubmodules`.
pub fn git_skip_submodules() -> u64 { unsafe { llb_GitSkipSubmodules() } }

/// Rust façade for `llb_GitSubDir`.
pub fn git_sub_dir(v: *mut c_char) -> u64 { unsafe { llb_GitSubDir(v) } }

/// Rust façade for `llb_HTTP`.
pub fn h_t_t_p(url: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_HTTP(url, opts, optsLen) } }

/// Rust façade for `llb_HTTPOption_SetHTTPOption`.
pub fn h_t_t_p_option_set_h_t_t_p_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_HTTPOption_SetHTTPOption(self_, arg0) } }

/// Rust façade for `llb_Header`.
pub fn header(header: u64) -> u64 { unsafe { llb_Header(header) } }

/// Rust façade for `llb_Image`.
pub fn image(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Image(r#ref, opts, optsLen) } }

/// Rust façade for `llb_ImageBlob`.
pub fn image_blob(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_ImageBlob(r#ref, opts, optsLen) } }

/// Rust façade for `llb_ImageBlobOCIStore`.
pub fn image_blob_o_c_i_store(sessionID: *mut c_char, storeID: *mut c_char) -> u64 { unsafe { llb_ImageBlobOCIStore(sessionID, storeID) } }

/// Rust façade for `llb_ImageBlobOption_SetImageBlobOption`.
pub fn image_blob_option_set_image_blob_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ImageBlobOption_SetImageBlobOption(self_, arg0) } }

/// Rust façade for `llb_ImageOption_SetImageOption`.
pub fn image_option_set_image_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ImageOption_SetImageOption(self_, arg0) } }

/// Rust façade for `llb_IncludePatterns`.
pub fn include_patterns(p: u64) -> u64 { unsafe { llb_IncludePatterns(p) } }

/// Rust façade for `llb_KeepGitDir`.
pub fn keep_git_dir() -> u64 { unsafe { llb_KeepGitDir() } }

/// Rust façade for `llb_KnownSSHHosts`.
pub fn known_s_s_h_hosts(key: *mut c_char) -> u64 { unsafe { llb_KnownSSHHosts(key) } }

/// Rust façade for `llb_Local`.
pub fn local(name: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Local(name, opts, optsLen) } }

/// Rust façade for `llb_LocalOption_SetLocalOption`.
pub fn local_option_set_local_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_LocalOption_SetLocalOption(self_, arg0) } }

/// Rust façade for `llb_MetadataOnlyTransfer`.
pub fn metadata_only_transfer(exceptions: u64) -> u64 { unsafe { llb_MetadataOnlyTransfer(exceptions) } }

/// Rust façade for `llb_MountSSHSock`.
pub fn mount_s_s_h_sock(sshID: *mut c_char) -> u64 { unsafe { llb_MountSSHSock(sshID) } }

/// Rust façade for `llb_NewSource`.
pub fn new_source(id: *mut c_char, attrs: u64, c: u64) -> u64 { unsafe { llb_NewSource(id, attrs, c) } }

/// Rust façade for `llb_OCIChecksum`.
pub fn o_c_i_checksum(dgst: *mut c_char) -> u64 { unsafe { llb_OCIChecksum(dgst) } }

/// Rust façade for `llb_OCILayerLimit`.
pub fn o_c_i_layer_limit(limit: i64) -> u64 { unsafe { llb_OCILayerLimit(limit) } }

/// Rust façade for `llb_OCILayout`.
pub fn o_c_i_layout(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_OCILayout(r#ref, opts, optsLen) } }

/// Rust façade for `llb_OCILayoutBlob`.
pub fn o_c_i_layout_blob(r#ref: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_OCILayoutBlob(r#ref, opts, optsLen) } }

/// Rust façade for `llb_OCILayoutOption_SetOCILayoutOption`.
pub fn o_c_i_layout_option_set_o_c_i_layout_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_OCILayoutOption_SetOCILayoutOption(self_, arg0) } }

/// Rust façade for `llb_OCIStore`.
pub fn o_c_i_store(sessionID: *mut c_char, storeID: *mut c_char) -> u64 { unsafe { llb_OCIStore(sessionID, storeID) } }

/// Rust façade for `llb_ResolveMode_SetImageOption`.
pub fn resolve_mode_set_image_option(self_: u64, ii: u64) -> u64 { unsafe { llb_ResolveMode_SetImageOption(self_, ii) } }

/// Rust façade for `llb_ResolveMode_String`.
pub fn resolve_mode_string(self_: u64) -> *mut c_char { unsafe { llb_ResolveMode_String(self_) } }

/// Rust façade for `llb_Scratch`.
pub fn scratch() -> u64 { unsafe { llb_Scratch() } }

/// Rust façade for `llb_SessionID`.
pub fn session_i_d(id: *mut c_char) -> u64 { unsafe { llb_SessionID(id) } }

/// Rust façade for `llb_SharedKeyHint`.
pub fn shared_key_hint(h: *mut c_char) -> u64 { unsafe { llb_SharedKeyHint(h) } }

/// Rust façade for `llb_SourceOp_Inputs`.
pub fn source_op_inputs(self_: u64) -> u64 { unsafe { llb_SourceOp_Inputs(self_) } }

/// Rust façade for `llb_SourceOp_Marshal`.
pub fn source_op_marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_SourceOp_Marshal(self_, ctx, constraints, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_SourceOp_Output`.
pub fn source_op_output(self_: u64) -> u64 { unsafe { llb_SourceOp_Output(self_) } }

/// Rust façade for `llb_SourceOp_Validate`.
pub fn source_op_validate(self_: u64, ctx: u64, c: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_SourceOp_Validate(self_, ctx, c, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_VerifyPGPSignature`.
pub fn verify_p_g_p_signature(info: u64) -> u64 { unsafe { llb_VerifyPGPSignature(info) } }

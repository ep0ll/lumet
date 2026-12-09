//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_ChmodOpt_SetCopyOption(self_: u64, mi: u64) -> u64;
    pub fn llb_ChownOpt_SetCopyOption(self_: u64, mi: u64) -> u64;
    pub fn llb_ChownOpt_SetMkdirOption(self_: u64, mi: u64) -> u64;
    pub fn llb_ChownOpt_SetMkfileOption(self_: u64, mi: u64) -> u64;
    pub fn llb_ChownOpt_SetSymlinkOption(self_: u64, si: u64) -> u64;
    pub fn llb_ChownOption_SetCopyOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ChownOption_SetMkdirOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ChownOption_SetMkfileOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ChownOption_SetSymlinkOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Copy(input: u64, src: *mut c_char, dest: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_CopyInfo_SetCopyOption(self_: u64, mi2: u64) -> u64;
    pub fn llb_CopyOption_SetCopyOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_CreatedTime_SetCopyOption(self_: u64, mi: u64) -> u64;
    pub fn llb_CreatedTime_SetMkdirOption(self_: u64, mi: u64) -> u64;
    pub fn llb_CreatedTime_SetMkfileOption(self_: u64, mi: u64) -> u64;
    pub fn llb_CreatedTime_SetSymlinkOption(self_: u64, si: u64) -> u64;
    pub fn llb_FileAction_Copy(self_: u64, input: u64, src: *mut c_char, dest: *mut c_char, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_FileAction_Mkdir(self_: u64, p: *mut c_char, m: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_FileAction_Mkfile(self_: u64, p: *mut c_char, m: u64, dt: *const c_void, dtLen: i64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_FileAction_Rm(self_: u64, p: *mut c_char, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_FileAction_Symlink(self_: u64, oldpath: *mut c_char, newpath: *mut c_char, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_FileAction_WithState(self_: u64, s: u64) -> u64;
    pub fn llb_FileOp_Inputs(self_: u64) -> u64;
    pub fn llb_FileOp_Marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_FileOp_Output(self_: u64) -> u64;
    pub fn llb_FileOp_Validate(self_: u64, arg0: u64, arg1: u64, outErr: *mut u64) -> u64;
    pub fn llb_Mkdir(p: *mut c_char, m: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_MkdirInfo_SetMkdirOption(self_: u64, mi2: u64) -> u64;
    pub fn llb_MkdirOption_SetMkdirOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Mkfile(p: *mut c_char, m: u64, dt: *const c_void, dtLen: i64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_MkfileInfo_SetMkfileOption(self_: u64, mi2: u64) -> u64;
    pub fn llb_MkfileOption_SetMkfileOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_NewFileOp(s: u64, action: u64, c: u64) -> u64;
    pub fn llb_Rm(p: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_RmInfo_SetRmOption(self_: u64, mi2: u64) -> u64;
    pub fn llb_RmOption_SetRmOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Symlink(oldpath: *mut c_char, newpath: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_SymlinkInfo_SetSymlinkOption(self_: u64, si2: u64) -> u64;
    pub fn llb_SymlinkOption_SetSymlinkOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_WithAllowNotFound(b: bool) -> u64;
    pub fn llb_WithAllowWildcard(b: bool) -> u64;
    pub fn llb_WithCreatedTime(t: u64) -> u64;
    pub fn llb_WithExcludePatterns(patterns: u64) -> u64;
    pub fn llb_WithParents(b: bool) -> u64;
    pub fn llb_WithUIDGID(uid: i64, gid: i64) -> u64;
    pub fn llb_WithUser(name: *mut c_char) -> u64;
}

/// Rust façade for `llb_ChmodOpt_SetCopyOption`.
pub fn chmod_opt_set_copy_option(self_: u64, mi: u64) -> u64 { unsafe { llb_ChmodOpt_SetCopyOption(self_, mi) } }

/// Rust façade for `llb_ChownOpt_SetCopyOption`.
pub fn chown_opt_set_copy_option(self_: u64, mi: u64) -> u64 { unsafe { llb_ChownOpt_SetCopyOption(self_, mi) } }

/// Rust façade for `llb_ChownOpt_SetMkdirOption`.
pub fn chown_opt_set_mkdir_option(self_: u64, mi: u64) -> u64 { unsafe { llb_ChownOpt_SetMkdirOption(self_, mi) } }

/// Rust façade for `llb_ChownOpt_SetMkfileOption`.
pub fn chown_opt_set_mkfile_option(self_: u64, mi: u64) -> u64 { unsafe { llb_ChownOpt_SetMkfileOption(self_, mi) } }

/// Rust façade for `llb_ChownOpt_SetSymlinkOption`.
pub fn chown_opt_set_symlink_option(self_: u64, si: u64) -> u64 { unsafe { llb_ChownOpt_SetSymlinkOption(self_, si) } }

/// Rust façade for `llb_ChownOption_SetCopyOption`.
pub fn chown_option_set_copy_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ChownOption_SetCopyOption(self_, arg0) } }

/// Rust façade for `llb_ChownOption_SetMkdirOption`.
pub fn chown_option_set_mkdir_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ChownOption_SetMkdirOption(self_, arg0) } }

/// Rust façade for `llb_ChownOption_SetMkfileOption`.
pub fn chown_option_set_mkfile_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ChownOption_SetMkfileOption(self_, arg0) } }

/// Rust façade for `llb_ChownOption_SetSymlinkOption`.
pub fn chown_option_set_symlink_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ChownOption_SetSymlinkOption(self_, arg0) } }

/// Rust façade for `llb_Copy`.
pub fn copy(input: u64, src: *mut c_char, dest: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Copy(input, src, dest, opts, optsLen) } }

/// Rust façade for `llb_CopyInfo_SetCopyOption`.
pub fn copy_info_set_copy_option(self_: u64, mi2: u64) -> u64 { unsafe { llb_CopyInfo_SetCopyOption(self_, mi2) } }

/// Rust façade for `llb_CopyOption_SetCopyOption`.
pub fn copy_option_set_copy_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_CopyOption_SetCopyOption(self_, arg0) } }

/// Rust façade for `llb_CreatedTime_SetCopyOption`.
pub fn created_time_set_copy_option(self_: u64, mi: u64) -> u64 { unsafe { llb_CreatedTime_SetCopyOption(self_, mi) } }

/// Rust façade for `llb_CreatedTime_SetMkdirOption`.
pub fn created_time_set_mkdir_option(self_: u64, mi: u64) -> u64 { unsafe { llb_CreatedTime_SetMkdirOption(self_, mi) } }

/// Rust façade for `llb_CreatedTime_SetMkfileOption`.
pub fn created_time_set_mkfile_option(self_: u64, mi: u64) -> u64 { unsafe { llb_CreatedTime_SetMkfileOption(self_, mi) } }

/// Rust façade for `llb_CreatedTime_SetSymlinkOption`.
pub fn created_time_set_symlink_option(self_: u64, si: u64) -> u64 { unsafe { llb_CreatedTime_SetSymlinkOption(self_, si) } }

/// Rust façade for `llb_FileAction_Copy`.
pub fn file_action_copy(self_: u64, input: u64, src: *mut c_char, dest: *mut c_char, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_FileAction_Copy(self_, input, src, dest, opt, optLen) } }

/// Rust façade for `llb_FileAction_Mkdir`.
pub fn file_action_mkdir(self_: u64, p: *mut c_char, m: u64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_FileAction_Mkdir(self_, p, m, opt, optLen) } }

/// Rust façade for `llb_FileAction_Mkfile`.
pub fn file_action_mkfile(self_: u64, p: *mut c_char, m: u64, dt: *const c_void, dtLen: i64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_FileAction_Mkfile(self_, p, m, dt, dtLen, opt, optLen) } }

/// Rust façade for `llb_FileAction_Rm`.
pub fn file_action_rm(self_: u64, p: *mut c_char, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_FileAction_Rm(self_, p, opt, optLen) } }

/// Rust façade for `llb_FileAction_Symlink`.
pub fn file_action_symlink(self_: u64, oldpath: *mut c_char, newpath: *mut c_char, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_FileAction_Symlink(self_, oldpath, newpath, opt, optLen) } }

/// Rust façade for `llb_FileAction_WithState`.
pub fn file_action_with_state(self_: u64, s: u64) -> u64 { unsafe { llb_FileAction_WithState(self_, s) } }

/// Rust façade for `llb_FileOp_Inputs`.
pub fn file_op_inputs(self_: u64) -> u64 { unsafe { llb_FileOp_Inputs(self_) } }

/// Rust façade for `llb_FileOp_Marshal`.
pub fn file_op_marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_FileOp_Marshal(self_, ctx, c, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_FileOp_Output`.
pub fn file_op_output(self_: u64) -> u64 { unsafe { llb_FileOp_Output(self_) } }

/// Rust façade for `llb_FileOp_Validate`.
pub fn file_op_validate(self_: u64, arg0: u64, arg1: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_FileOp_Validate(self_, arg0, arg1, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_Mkdir`.
pub fn mkdir(p: *mut c_char, m: u64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_Mkdir(p, m, opt, optLen) } }

/// Rust façade for `llb_MkdirInfo_SetMkdirOption`.
pub fn mkdir_info_set_mkdir_option(self_: u64, mi2: u64) -> u64 { unsafe { llb_MkdirInfo_SetMkdirOption(self_, mi2) } }

/// Rust façade for `llb_MkdirOption_SetMkdirOption`.
pub fn mkdir_option_set_mkdir_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_MkdirOption_SetMkdirOption(self_, arg0) } }

/// Rust façade for `llb_Mkfile`.
pub fn mkfile(p: *mut c_char, m: u64, dt: *const c_void, dtLen: i64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Mkfile(p, m, dt, dtLen, opts, optsLen) } }

/// Rust façade for `llb_MkfileInfo_SetMkfileOption`.
pub fn mkfile_info_set_mkfile_option(self_: u64, mi2: u64) -> u64 { unsafe { llb_MkfileInfo_SetMkfileOption(self_, mi2) } }

/// Rust façade for `llb_MkfileOption_SetMkfileOption`.
pub fn mkfile_option_set_mkfile_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_MkfileOption_SetMkfileOption(self_, arg0) } }

/// Rust façade for `llb_NewFileOp`.
pub fn new_file_op(s: u64, action: u64, c: u64) -> u64 { unsafe { llb_NewFileOp(s, action, c) } }

/// Rust façade for `llb_Rm`.
pub fn rm(p: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Rm(p, opts, optsLen) } }

/// Rust façade for `llb_RmInfo_SetRmOption`.
pub fn rm_info_set_rm_option(self_: u64, mi2: u64) -> u64 { unsafe { llb_RmInfo_SetRmOption(self_, mi2) } }

/// Rust façade for `llb_RmOption_SetRmOption`.
pub fn rm_option_set_rm_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_RmOption_SetRmOption(self_, arg0) } }

/// Rust façade for `llb_Symlink`.
pub fn symlink(oldpath: *mut c_char, newpath: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Symlink(oldpath, newpath, opts, optsLen) } }

/// Rust façade for `llb_SymlinkInfo_SetSymlinkOption`.
pub fn symlink_info_set_symlink_option(self_: u64, si2: u64) -> u64 { unsafe { llb_SymlinkInfo_SetSymlinkOption(self_, si2) } }

/// Rust façade for `llb_SymlinkOption_SetSymlinkOption`.
pub fn symlink_option_set_symlink_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_SymlinkOption_SetSymlinkOption(self_, arg0) } }

/// Rust façade for `llb_WithAllowNotFound`.
pub fn with_allow_not_found(b: bool) -> u64 { unsafe { llb_WithAllowNotFound(b) } }

/// Rust façade for `llb_WithAllowWildcard`.
pub fn with_allow_wildcard(b: bool) -> u64 { unsafe { llb_WithAllowWildcard(b) } }

/// Rust façade for `llb_WithCreatedTime`.
pub fn with_created_time(t: u64) -> u64 { unsafe { llb_WithCreatedTime(t) } }

/// Rust façade for `llb_WithExcludePatterns`.
pub fn with_exclude_patterns(patterns: u64) -> u64 { unsafe { llb_WithExcludePatterns(patterns) } }

/// Rust façade for `llb_WithParents`.
pub fn with_parents(b: bool) -> u64 { unsafe { llb_WithParents(b) } }

/// Rust façade for `llb_WithUIDGID`.
pub fn with_u_i_d_g_i_d(uid: i64, gid: i64) -> u64 { unsafe { llb_WithUIDGID(uid, gid) } }

/// Rust façade for `llb_WithUser`.
pub fn with_user(name: *mut c_char) -> u64 { unsafe { llb_WithUser(name) } }

//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Get_CDIDeviceOptional() -> u64;
    pub fn llb_Get_CacheMountLocked() -> i64;
    pub fn llb_Get_CacheMountPrivate() -> i64;
    pub fn llb_Get_CacheMountShared() -> i64;
    pub fn llb_Get_MountContentCacheDefault() -> i64;
    pub fn llb_Get_MountContentCacheOff() -> i64;
    pub fn llb_Get_MountContentCacheOn() -> i64;
    pub fn llb_Get_NetModeHost() -> i32;
    pub fn llb_Get_NetModeNone() -> i32;
    pub fn llb_Get_NetModeSandbox() -> i32;
    pub fn llb_Get_SSHOptional() -> u64;
    pub fn llb_Get_SecretOptional() -> u64;
    pub fn llb_Get_SecurityModeInsecure() -> i32;
    pub fn llb_Get_SecurityModeSandbox() -> i32;
    pub fn llb_Get_UlimitCPU() -> *mut c_char;
    pub fn llb_Get_UlimitCore() -> *mut c_char;
    pub fn llb_Get_UlimitData() -> *mut c_char;
    pub fn llb_Get_UlimitFsize() -> *mut c_char;
    pub fn llb_Get_UlimitLocks() -> *mut c_char;
    pub fn llb_Get_UlimitMemlock() -> *mut c_char;
    pub fn llb_Get_UlimitMsgqueue() -> *mut c_char;
    pub fn llb_Get_UlimitNice() -> *mut c_char;
    pub fn llb_Get_UlimitNofile() -> *mut c_char;
    pub fn llb_Get_UlimitNproc() -> *mut c_char;
    pub fn llb_Get_UlimitRss() -> *mut c_char;
    pub fn llb_Get_UlimitRtprio() -> *mut c_char;
    pub fn llb_Get_UlimitRttime() -> *mut c_char;
    pub fn llb_Get_UlimitSigpending() -> *mut c_char;
    pub fn llb_Get_UlimitStack() -> *mut c_char;
    pub fn llb_AddCDIDevice(opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_AddExtraHost(host: *mut c_char, ip: u64) -> u64;
    pub fn llb_AddMount(dest: *mut c_char, mountState: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_AddSSHSocket(opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_AddSecret(dest: *mut c_char, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_AddSecretWithDest(src: *mut c_char, dest: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_AddUlimit(name: *mut c_char, soft: i64, hard: i64) -> u64;
    pub fn llb_Args(a: u64) -> u64;
    pub fn llb_AsPersistentCacheDir(id: *mut c_char, sharing: i64) -> u64;
    pub fn llb_CDIDeviceName(name: *mut c_char) -> u64;
    pub fn llb_CDIDeviceOption_SetCDIDeviceOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ContentCache(cache: i64) -> u64;
    pub fn llb_ExecOp_AddMount(self_: u64, target: *mut c_char, source: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_ExecOp_GetMount(self_: u64, target: *mut c_char) -> u64;
    pub fn llb_ExecOp_Inputs(self_: u64) -> u64;
    pub fn llb_ExecOp_Marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_ExecOp_Output(self_: u64) -> u64;
    pub fn llb_ExecOp_Validate(self_: u64, ctx: u64, c: u64, outErr: *mut u64) -> u64;
    pub fn llb_ExecState_AddMount(self_: u64, target: *mut c_char, source: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_ExecState_GetMount(self_: u64, target: *mut c_char) -> u64;
    pub fn llb_ExecState_Root(self_: u64) -> u64;
    pub fn llb_NewExecOp(base: u64, proxyEnv: u64, readOnly: bool, c: u64) -> u64;
    pub fn llb_ReadonlyRootFS() -> u64;
    pub fn llb_RunOption_SetRunOption(self_: u64, es: u64) -> u64;
    pub fn llb_SSHID(id: *mut c_char) -> u64;
    pub fn llb_SSHOption_SetSSHOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_SSHSocketOpt(target: *mut c_char, uid: i64, gid: i64, mode: i64) -> u64;
    pub fn llb_SSHSocketTarget(target: *mut c_char) -> u64;
    pub fn llb_SecretAsEnv(v: bool) -> u64;
    pub fn llb_SecretAsEnvName(v: *mut c_char) -> u64;
    pub fn llb_SecretFileOpt(uid: i64, gid: i64, mode: i64) -> u64;
    pub fn llb_SecretID(id: *mut c_char) -> u64;
    pub fn llb_SecretOption_SetSecretOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_Shlex(str: *mut c_char) -> u64;
    pub fn llb_Shlexf(str: *mut c_char, v: *const u64, vLen: i64) -> u64;
    pub fn llb_SourcePath(src: *mut c_char) -> u64;
    pub fn llb_StateOption_SetRunOption(self_: u64, ei: u64) -> u64;
    pub fn llb_Tmpfs(opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_TmpfsOption_SetTmpfsOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_TmpfsSize(b: i64) -> u64;
    pub fn llb_ValidExitCodes(codes: *const u64, codesLen: i64) -> u64;
    pub fn llb_With(so: *const u64, soLen: i64) -> u64;
    pub fn llb_WithCgroupParent(cp: *mut c_char) -> u64;
    pub fn llb_WithProxy(ps: u64) -> u64;
}

/// Rust façade for `llb_Get_CDIDeviceOptional`.
pub fn get_c_d_i_device_optional() -> u64 { unsafe { llb_Get_CDIDeviceOptional() } }

/// Rust façade for `llb_Get_CacheMountLocked`.
pub fn get_cache_mount_locked() -> i64 { unsafe { llb_Get_CacheMountLocked() } }

/// Rust façade for `llb_Get_CacheMountPrivate`.
pub fn get_cache_mount_private() -> i64 { unsafe { llb_Get_CacheMountPrivate() } }

/// Rust façade for `llb_Get_CacheMountShared`.
pub fn get_cache_mount_shared() -> i64 { unsafe { llb_Get_CacheMountShared() } }

/// Rust façade for `llb_Get_MountContentCacheDefault`.
pub fn get_mount_content_cache_default() -> i64 { unsafe { llb_Get_MountContentCacheDefault() } }

/// Rust façade for `llb_Get_MountContentCacheOff`.
pub fn get_mount_content_cache_off() -> i64 { unsafe { llb_Get_MountContentCacheOff() } }

/// Rust façade for `llb_Get_MountContentCacheOn`.
pub fn get_mount_content_cache_on() -> i64 { unsafe { llb_Get_MountContentCacheOn() } }

/// Rust façade for `llb_Get_NetModeHost`.
pub fn get_net_mode_host() -> i32 { unsafe { llb_Get_NetModeHost() } }

/// Rust façade for `llb_Get_NetModeNone`.
pub fn get_net_mode_none() -> i32 { unsafe { llb_Get_NetModeNone() } }

/// Rust façade for `llb_Get_NetModeSandbox`.
pub fn get_net_mode_sandbox() -> i32 { unsafe { llb_Get_NetModeSandbox() } }

/// Rust façade for `llb_Get_SSHOptional`.
pub fn get_s_s_h_optional() -> u64 { unsafe { llb_Get_SSHOptional() } }

/// Rust façade for `llb_Get_SecretOptional`.
pub fn get_secret_optional() -> u64 { unsafe { llb_Get_SecretOptional() } }

/// Rust façade for `llb_Get_SecurityModeInsecure`.
pub fn get_security_mode_insecure() -> i32 { unsafe { llb_Get_SecurityModeInsecure() } }

/// Rust façade for `llb_Get_SecurityModeSandbox`.
pub fn get_security_mode_sandbox() -> i32 { unsafe { llb_Get_SecurityModeSandbox() } }

/// Rust façade for `llb_Get_UlimitCPU`.
pub fn get_ulimit_c_p_u() -> *mut c_char { unsafe { llb_Get_UlimitCPU() } }

/// Rust façade for `llb_Get_UlimitCore`.
pub fn get_ulimit_core() -> *mut c_char { unsafe { llb_Get_UlimitCore() } }

/// Rust façade for `llb_Get_UlimitData`.
pub fn get_ulimit_data() -> *mut c_char { unsafe { llb_Get_UlimitData() } }

/// Rust façade for `llb_Get_UlimitFsize`.
pub fn get_ulimit_fsize() -> *mut c_char { unsafe { llb_Get_UlimitFsize() } }

/// Rust façade for `llb_Get_UlimitLocks`.
pub fn get_ulimit_locks() -> *mut c_char { unsafe { llb_Get_UlimitLocks() } }

/// Rust façade for `llb_Get_UlimitMemlock`.
pub fn get_ulimit_memlock() -> *mut c_char { unsafe { llb_Get_UlimitMemlock() } }

/// Rust façade for `llb_Get_UlimitMsgqueue`.
pub fn get_ulimit_msgqueue() -> *mut c_char { unsafe { llb_Get_UlimitMsgqueue() } }

/// Rust façade for `llb_Get_UlimitNice`.
pub fn get_ulimit_nice() -> *mut c_char { unsafe { llb_Get_UlimitNice() } }

/// Rust façade for `llb_Get_UlimitNofile`.
pub fn get_ulimit_nofile() -> *mut c_char { unsafe { llb_Get_UlimitNofile() } }

/// Rust façade for `llb_Get_UlimitNproc`.
pub fn get_ulimit_nproc() -> *mut c_char { unsafe { llb_Get_UlimitNproc() } }

/// Rust façade for `llb_Get_UlimitRss`.
pub fn get_ulimit_rss() -> *mut c_char { unsafe { llb_Get_UlimitRss() } }

/// Rust façade for `llb_Get_UlimitRtprio`.
pub fn get_ulimit_rtprio() -> *mut c_char { unsafe { llb_Get_UlimitRtprio() } }

/// Rust façade for `llb_Get_UlimitRttime`.
pub fn get_ulimit_rttime() -> *mut c_char { unsafe { llb_Get_UlimitRttime() } }

/// Rust façade for `llb_Get_UlimitSigpending`.
pub fn get_ulimit_sigpending() -> *mut c_char { unsafe { llb_Get_UlimitSigpending() } }

/// Rust façade for `llb_Get_UlimitStack`.
pub fn get_ulimit_stack() -> *mut c_char { unsafe { llb_Get_UlimitStack() } }

/// Rust façade for `llb_AddCDIDevice`.
pub fn add_c_d_i_device(opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_AddCDIDevice(opts, optsLen) } }

/// Rust façade for `llb_AddExtraHost`.
pub fn add_extra_host(host: *mut c_char, ip: u64) -> u64 { unsafe { llb_AddExtraHost(host, ip) } }

/// Rust façade for `llb_AddMount`.
pub fn add_mount(dest: *mut c_char, mountState: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_AddMount(dest, mountState, opts, optsLen) } }

/// Rust façade for `llb_AddSSHSocket`.
pub fn add_s_s_h_socket(opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_AddSSHSocket(opts, optsLen) } }

/// Rust façade for `llb_AddSecret`.
pub fn add_secret(dest: *mut c_char, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_AddSecret(dest, opts, optsLen) } }

/// Rust façade for `llb_AddSecretWithDest`.
pub fn add_secret_with_dest(src: *mut c_char, dest: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_AddSecretWithDest(src, dest, opts, optsLen) } }

/// Rust façade for `llb_AddUlimit`.
pub fn add_ulimit(name: *mut c_char, soft: i64, hard: i64) -> u64 { unsafe { llb_AddUlimit(name, soft, hard) } }

/// Rust façade for `llb_Args`.
pub fn args(a: u64) -> u64 { unsafe { llb_Args(a) } }

/// Rust façade for `llb_AsPersistentCacheDir`.
pub fn as_persistent_cache_dir(id: *mut c_char, sharing: i64) -> u64 { unsafe { llb_AsPersistentCacheDir(id, sharing) } }

/// Rust façade for `llb_CDIDeviceName`.
pub fn c_d_i_device_name(name: *mut c_char) -> u64 { unsafe { llb_CDIDeviceName(name) } }

/// Rust façade for `llb_CDIDeviceOption_SetCDIDeviceOption`.
pub fn c_d_i_device_option_set_c_d_i_device_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_CDIDeviceOption_SetCDIDeviceOption(self_, arg0) } }

/// Rust façade for `llb_ContentCache`.
pub fn content_cache(cache: i64) -> u64 { unsafe { llb_ContentCache(cache) } }

/// Rust façade for `llb_ExecOp_AddMount`.
pub fn exec_op_add_mount(self_: u64, target: *mut c_char, source: u64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_ExecOp_AddMount(self_, target, source, opt, optLen) } }

/// Rust façade for `llb_ExecOp_GetMount`.
pub fn exec_op_get_mount(self_: u64, target: *mut c_char) -> u64 { unsafe { llb_ExecOp_GetMount(self_, target) } }

/// Rust façade for `llb_ExecOp_Inputs`.
pub fn exec_op_inputs(self_: u64) -> u64 { unsafe { llb_ExecOp_Inputs(self_) } }

/// Rust façade for `llb_ExecOp_Marshal`.
pub fn exec_op_marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_ExecOp_Marshal(self_, ctx, c, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_ExecOp_Output`.
pub fn exec_op_output(self_: u64) -> u64 { unsafe { llb_ExecOp_Output(self_) } }

/// Rust façade for `llb_ExecOp_Validate`.
pub fn exec_op_validate(self_: u64, ctx: u64, c: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_ExecOp_Validate(self_, ctx, c, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_ExecState_AddMount`.
pub fn exec_state_add_mount(self_: u64, target: *mut c_char, source: u64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_ExecState_AddMount(self_, target, source, opt, optLen) } }

/// Rust façade for `llb_ExecState_GetMount`.
pub fn exec_state_get_mount(self_: u64, target: *mut c_char) -> u64 { unsafe { llb_ExecState_GetMount(self_, target) } }

/// Rust façade for `llb_ExecState_Root`.
pub fn exec_state_root(self_: u64) -> u64 { unsafe { llb_ExecState_Root(self_) } }

/// Rust façade for `llb_NewExecOp`.
pub fn new_exec_op(base: u64, proxyEnv: u64, readOnly: bool, c: u64) -> u64 { unsafe { llb_NewExecOp(base, proxyEnv, readOnly, c) } }

/// Rust façade for `llb_ReadonlyRootFS`.
pub fn readonly_root_f_s() -> u64 { unsafe { llb_ReadonlyRootFS() } }

/// Rust façade for `llb_RunOption_SetRunOption`.
pub fn run_option_set_run_option(self_: u64, es: u64) -> u64 { unsafe { llb_RunOption_SetRunOption(self_, es) } }

/// Rust façade for `llb_SSHID`.
pub fn s_s_h_i_d(id: *mut c_char) -> u64 { unsafe { llb_SSHID(id) } }

/// Rust façade for `llb_SSHOption_SetSSHOption`.
pub fn s_s_h_option_set_s_s_h_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_SSHOption_SetSSHOption(self_, arg0) } }

/// Rust façade for `llb_SSHSocketOpt`.
pub fn s_s_h_socket_opt(target: *mut c_char, uid: i64, gid: i64, mode: i64) -> u64 { unsafe { llb_SSHSocketOpt(target, uid, gid, mode) } }

/// Rust façade for `llb_SSHSocketTarget`.
pub fn s_s_h_socket_target(target: *mut c_char) -> u64 { unsafe { llb_SSHSocketTarget(target) } }

/// Rust façade for `llb_SecretAsEnv`.
pub fn secret_as_env(v: bool) -> u64 { unsafe { llb_SecretAsEnv(v) } }

/// Rust façade for `llb_SecretAsEnvName`.
pub fn secret_as_env_name(v: *mut c_char) -> u64 { unsafe { llb_SecretAsEnvName(v) } }

/// Rust façade for `llb_SecretFileOpt`.
pub fn secret_file_opt(uid: i64, gid: i64, mode: i64) -> u64 { unsafe { llb_SecretFileOpt(uid, gid, mode) } }

/// Rust façade for `llb_SecretID`.
pub fn secret_i_d(id: *mut c_char) -> u64 { unsafe { llb_SecretID(id) } }

/// Rust façade for `llb_SecretOption_SetSecretOption`.
pub fn secret_option_set_secret_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_SecretOption_SetSecretOption(self_, arg0) } }

/// Rust façade for `llb_Shlex`.
pub fn shlex(str: *mut c_char) -> u64 { unsafe { llb_Shlex(str) } }

/// Rust façade for `llb_Shlexf`.
pub fn shlexf(str: *mut c_char, v: *const u64, vLen: i64) -> u64 { unsafe { llb_Shlexf(str, v, vLen) } }

/// Rust façade for `llb_SourcePath`.
pub fn source_path(src: *mut c_char) -> u64 { unsafe { llb_SourcePath(src) } }

/// Rust façade for `llb_StateOption_SetRunOption`.
pub fn state_option_set_run_option(self_: u64, ei: u64) -> u64 { unsafe { llb_StateOption_SetRunOption(self_, ei) } }

/// Rust façade for `llb_Tmpfs`.
pub fn tmpfs(opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Tmpfs(opts, optsLen) } }

/// Rust façade for `llb_TmpfsOption_SetTmpfsOption`.
pub fn tmpfs_option_set_tmpfs_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_TmpfsOption_SetTmpfsOption(self_, arg0) } }

/// Rust façade for `llb_TmpfsSize`.
pub fn tmpfs_size(b: i64) -> u64 { unsafe { llb_TmpfsSize(b) } }

/// Rust façade for `llb_ValidExitCodes`.
pub fn valid_exit_codes(codes: *const u64, codesLen: i64) -> u64 { unsafe { llb_ValidExitCodes(codes, codesLen) } }

/// Rust façade for `llb_With`.
pub fn with(so: *const u64, soLen: i64) -> u64 { unsafe { llb_With(so, soLen) } }

/// Rust façade for `llb_WithCgroupParent`.
pub fn with_cgroup_parent(cp: *mut c_char) -> u64 { unsafe { llb_WithCgroupParent(cp) } }

/// Rust façade for `llb_WithProxy`.
pub fn with_proxy(ps: u64) -> u64 { unsafe { llb_WithProxy(ps) } }

//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Get_Darwin() -> u64;
    pub fn llb_Get_IgnoreCache() -> u64;
    pub fn llb_Get_LinuxAmd64() -> u64;
    pub fn llb_Get_LinuxArm() -> u64;
    pub fn llb_Get_LinuxArm64() -> u64;
    pub fn llb_Get_LinuxArmel() -> u64;
    pub fn llb_Get_LinuxArmhf() -> u64;
    pub fn llb_Get_LinuxPpc64() -> u64;
    pub fn llb_Get_LinuxPpc64le() -> u64;
    pub fn llb_Get_LinuxRiscv64() -> u64;
    pub fn llb_Get_LinuxS390x() -> u64;
    pub fn llb_Get_Windows() -> u64;
    pub fn llb_CPUPeriod(period: u64) -> u64;
    pub fn llb_CPUQuota(quota: i64) -> u64;
    pub fn llb_CPUShares(shares: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetConstraintsOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetGitOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetHTTPOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetImageBlobOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetImageOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetLocalOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetOCILayoutOption(self_: u64, arg0: u64) -> u64;
    pub fn llb_ConstraintsOpt_SetRunOption(self_: u64, es: u64) -> u64;
    pub fn llb_CpusetCpus(cpus: *mut c_char) -> u64;
    pub fn llb_CpusetMems(mems: *mut c_char) -> u64;
    pub fn llb_LocalUniqueID(v: *mut c_char) -> u64;
    pub fn llb_MemoryLimit(limit: i64) -> u64;
    pub fn llb_MemorySwapLimit(limit: i64) -> u64;
    pub fn llb_NewConstraints(co: *const u64, coLen: i64) -> u64;
    pub fn llb_NewOpMetadata(mpb: u64) -> u64;
    pub fn llb_NewState(o: u64) -> u64;
    pub fn llb_OpMetadata_FromPB(self_: u64, mpb: u64) -> u64;
    pub fn llb_OpMetadata_ToPB(self_: u64) -> u64;
    pub fn llb_Output_ToInput(self_: u64, arg0: u64, arg1: u64, outErr: *mut u64) -> u64;
    pub fn llb_Output_Vertex(self_: u64, arg0: u64, arg1: u64) -> u64;
    pub fn llb_Platform(p: u64) -> u64;
    pub fn llb_ProgressGroup(id: *mut c_char, name: *mut c_char, weak: bool) -> u64;
    pub fn llb_Require(filters: *const u64, filtersLen: i64) -> u64;
    pub fn llb_State_AddEnv(self_: u64, key: *mut c_char, value: *mut c_char) -> u64;
    pub fn llb_State_AddEnvf(self_: u64, key: *mut c_char, value: *mut c_char, v: *const u64, vLen: i64) -> u64;
    pub fn llb_State_AddExtraHost(self_: u64, host: *mut c_char, ip: u64) -> u64;
    pub fn llb_State_AddUlimit(self_: u64, name: *mut c_char, soft: i64, hard: i64) -> u64;
    pub fn llb_State_Async(self_: u64, f: u64) -> u64;
    pub fn llb_State_DelEnv(self_: u64, key: *mut c_char) -> u64;
    pub fn llb_State_Dir(self_: u64, str: *mut c_char) -> u64;
    pub fn llb_State_Dirf(self_: u64, str: *mut c_char, v: *const u64, vLen: i64) -> u64;
    pub fn llb_State_Env(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_File(self_: u64, a: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_State_GetArgs(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_GetDir(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_State_GetEnv(self_: u64, ctx: u64, key: *mut c_char, co: *const u64, coLen: i64, out1: *mut bool, outErr: *mut u64) -> *mut c_char;
    pub fn llb_State_GetHostname(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_State_GetNetwork(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> i32;
    pub fn llb_State_GetPlatform(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_GetSecurity(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> i32;
    pub fn llb_State_Hostname(self_: u64, v: *mut c_char) -> u64;
    pub fn llb_State_Marshal(self_: u64, ctx: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_Network(self_: u64, n: i32) -> u64;
    pub fn llb_State_Output(self_: u64) -> u64;
    pub fn llb_State_Platform(self_: u64, p: u64) -> u64;
    pub fn llb_State_Requires(self_: u64, id: *mut c_char, deps: *const u64, depsLen: i64) -> u64;
    pub fn llb_State_Reset(self_: u64, s2: u64) -> u64;
    pub fn llb_State_Run(self_: u64, ro: *const u64, roLen: i64) -> u64;
    pub fn llb_State_Security(self_: u64, n: i32) -> u64;
    pub fn llb_State_SetMarshalDefaults(self_: u64, co: *const u64, coLen: i64) -> u64;
    pub fn llb_State_User(self_: u64, v: *mut c_char) -> u64;
    pub fn llb_State_Validate(self_: u64, ctx: u64, c: u64, outErr: *mut u64) -> u64;
    pub fn llb_State_Value(self_: u64, ctx: u64, k: u64, co: *const u64, coLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_With(self_: u64, so: *const u64, soLen: i64) -> u64;
    pub fn llb_State_WithCgroupParent(self_: u64, cp: *mut c_char) -> u64;
    pub fn llb_State_WithImageConfig(self_: u64, c: *const c_void, cLen: i64, outErr: *mut u64) -> u64;
    pub fn llb_State_WithOutput(self_: u64, o: u64) -> u64;
    pub fn llb_State_WithValue(self_: u64, k: u64, v: u64) -> u64;
    pub fn llb_Vertex_Inputs(self_: u64) -> u64;
    pub fn llb_Vertex_Marshal(self_: u64, arg0: u64, arg1: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_Vertex_Output(self_: u64) -> u64;
    pub fn llb_Vertex_Validate(self_: u64, arg0: u64, arg1: u64, outErr: *mut u64) -> u64;
    pub fn llb_WithCaps(caps: u64) -> u64;
    pub fn llb_WithCustomName(name: *mut c_char) -> u64;
    pub fn llb_WithCustomNamef(name: *mut c_char, a: *const u64, aLen: i64) -> u64;
    pub fn llb_WithDescription(m: u64) -> u64;
    pub fn llb_WithExportCache() -> u64;
    pub fn llb_WithLinuxResources(res: u64) -> u64;
    pub fn llb_WithoutDefaultExportCache() -> u64;
    pub fn llb_WithoutExportCache() -> u64;
}

/// Rust façade for `llb_Get_Darwin`.
pub fn get_darwin() -> u64 { unsafe { llb_Get_Darwin() } }

/// Rust façade for `llb_Get_IgnoreCache`.
pub fn get_ignore_cache() -> u64 { unsafe { llb_Get_IgnoreCache() } }

/// Rust façade for `llb_Get_LinuxAmd64`.
pub fn get_linux_amd64() -> u64 { unsafe { llb_Get_LinuxAmd64() } }

/// Rust façade for `llb_Get_LinuxArm`.
pub fn get_linux_arm() -> u64 { unsafe { llb_Get_LinuxArm() } }

/// Rust façade for `llb_Get_LinuxArm64`.
pub fn get_linux_arm64() -> u64 { unsafe { llb_Get_LinuxArm64() } }

/// Rust façade for `llb_Get_LinuxArmel`.
pub fn get_linux_armel() -> u64 { unsafe { llb_Get_LinuxArmel() } }

/// Rust façade for `llb_Get_LinuxArmhf`.
pub fn get_linux_armhf() -> u64 { unsafe { llb_Get_LinuxArmhf() } }

/// Rust façade for `llb_Get_LinuxPpc64`.
pub fn get_linux_ppc64() -> u64 { unsafe { llb_Get_LinuxPpc64() } }

/// Rust façade for `llb_Get_LinuxPpc64le`.
pub fn get_linux_ppc64le() -> u64 { unsafe { llb_Get_LinuxPpc64le() } }

/// Rust façade for `llb_Get_LinuxRiscv64`.
pub fn get_linux_riscv64() -> u64 { unsafe { llb_Get_LinuxRiscv64() } }

/// Rust façade for `llb_Get_LinuxS390x`.
pub fn get_linux_s390x() -> u64 { unsafe { llb_Get_LinuxS390x() } }

/// Rust façade for `llb_Get_Windows`.
pub fn get_windows() -> u64 { unsafe { llb_Get_Windows() } }

/// Rust façade for `llb_CPUPeriod`.
pub fn c_p_u_period(period: u64) -> u64 { unsafe { llb_CPUPeriod(period) } }

/// Rust façade for `llb_CPUQuota`.
pub fn c_p_u_quota(quota: i64) -> u64 { unsafe { llb_CPUQuota(quota) } }

/// Rust façade for `llb_CPUShares`.
pub fn c_p_u_shares(shares: u64) -> u64 { unsafe { llb_CPUShares(shares) } }

/// Rust façade for `llb_ConstraintsOpt_SetConstraintsOption`.
pub fn constraints_opt_set_constraints_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetConstraintsOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetGitOption`.
pub fn constraints_opt_set_git_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetGitOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetHTTPOption`.
pub fn constraints_opt_set_h_t_t_p_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetHTTPOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetImageBlobOption`.
pub fn constraints_opt_set_image_blob_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetImageBlobOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetImageOption`.
pub fn constraints_opt_set_image_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetImageOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetLocalOption`.
pub fn constraints_opt_set_local_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetLocalOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetOCILayoutOption`.
pub fn constraints_opt_set_o_c_i_layout_option(self_: u64, arg0: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetOCILayoutOption(self_, arg0) } }

/// Rust façade for `llb_ConstraintsOpt_SetRunOption`.
pub fn constraints_opt_set_run_option(self_: u64, es: u64) -> u64 { unsafe { llb_ConstraintsOpt_SetRunOption(self_, es) } }

/// Rust façade for `llb_CpusetCpus`.
pub fn cpuset_cpus(cpus: *mut c_char) -> u64 { unsafe { llb_CpusetCpus(cpus) } }

/// Rust façade for `llb_CpusetMems`.
pub fn cpuset_mems(mems: *mut c_char) -> u64 { unsafe { llb_CpusetMems(mems) } }

/// Rust façade for `llb_LocalUniqueID`.
pub fn local_unique_i_d(v: *mut c_char) -> u64 { unsafe { llb_LocalUniqueID(v) } }

/// Rust façade for `llb_MemoryLimit`.
pub fn memory_limit(limit: i64) -> u64 { unsafe { llb_MemoryLimit(limit) } }

/// Rust façade for `llb_MemorySwapLimit`.
pub fn memory_swap_limit(limit: i64) -> u64 { unsafe { llb_MemorySwapLimit(limit) } }

/// Rust façade for `llb_NewConstraints`.
pub fn new_constraints(co: *const u64, coLen: i64) -> u64 { unsafe { llb_NewConstraints(co, coLen) } }

/// Rust façade for `llb_NewOpMetadata`.
pub fn new_op_metadata(mpb: u64) -> u64 { unsafe { llb_NewOpMetadata(mpb) } }

/// Rust façade for `llb_NewState`.
pub fn new_state(o: u64) -> u64 { unsafe { llb_NewState(o) } }

/// Rust façade for `llb_OpMetadata_FromPB`.
pub fn op_metadata_from_p_b(self_: u64, mpb: u64) -> u64 { unsafe { llb_OpMetadata_FromPB(self_, mpb) } }

/// Rust façade for `llb_OpMetadata_ToPB`.
pub fn op_metadata_to_p_b(self_: u64) -> u64 { unsafe { llb_OpMetadata_ToPB(self_) } }

/// Rust façade for `llb_Output_ToInput`.
pub fn output_to_input(self_: u64, arg0: u64, arg1: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_Output_ToInput(self_, arg0, arg1, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_Output_Vertex`.
pub fn output_vertex(self_: u64, arg0: u64, arg1: u64) -> u64 { unsafe { llb_Output_Vertex(self_, arg0, arg1) } }

/// Rust façade for `llb_Platform`.
pub fn platform(p: u64) -> u64 { unsafe { llb_Platform(p) } }

/// Rust façade for `llb_ProgressGroup`.
pub fn progress_group(id: *mut c_char, name: *mut c_char, weak: bool) -> u64 { unsafe { llb_ProgressGroup(id, name, weak) } }

/// Rust façade for `llb_Require`.
pub fn require(filters: *const u64, filtersLen: i64) -> u64 { unsafe { llb_Require(filters, filtersLen) } }

/// Rust façade for `llb_State_AddEnv`.
pub fn state_add_env(self_: u64, key: *mut c_char, value: *mut c_char) -> u64 { unsafe { llb_State_AddEnv(self_, key, value) } }

/// Rust façade for `llb_State_AddEnvf`.
pub fn state_add_envf(self_: u64, key: *mut c_char, value: *mut c_char, v: *const u64, vLen: i64) -> u64 { unsafe { llb_State_AddEnvf(self_, key, value, v, vLen) } }

/// Rust façade for `llb_State_AddExtraHost`.
pub fn state_add_extra_host(self_: u64, host: *mut c_char, ip: u64) -> u64 { unsafe { llb_State_AddExtraHost(self_, host, ip) } }

/// Rust façade for `llb_State_AddUlimit`.
pub fn state_add_ulimit(self_: u64, name: *mut c_char, soft: i64, hard: i64) -> u64 { unsafe { llb_State_AddUlimit(self_, name, soft, hard) } }

/// Rust façade for `llb_State_Async`.
pub fn state_async(self_: u64, f: u64) -> u64 { unsafe { llb_State_Async(self_, f) } }

/// Rust façade for `llb_State_DelEnv`.
pub fn state_del_env(self_: u64, key: *mut c_char) -> u64 { unsafe { llb_State_DelEnv(self_, key) } }

/// Rust façade for `llb_State_Dir`.
pub fn state_dir(self_: u64, str: *mut c_char) -> u64 { unsafe { llb_State_Dir(self_, str) } }

/// Rust façade for `llb_State_Dirf`.
pub fn state_dirf(self_: u64, str: *mut c_char, v: *const u64, vLen: i64) -> u64 { unsafe { llb_State_Dirf(self_, str, v, vLen) } }

/// Rust façade for `llb_State_Env`.
pub fn state_env(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_Env(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_File`.
pub fn state_file(self_: u64, a: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_State_File(self_, a, opts, optsLen) } }

/// Rust façade for `llb_State_GetArgs`.
pub fn state_get_args(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_GetArgs(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetDir`.
pub fn state_get_dir(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_State_GetDir(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetEnv`.
pub fn state_get_env(self_: u64, ctx: u64, key: *mut c_char, co: *const u64, coLen: i64, out1: *mut bool) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_State_GetEnv(self_, ctx, key, co, coLen, out1, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetHostname`.
pub fn state_get_hostname(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_State_GetHostname(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetNetwork`.
pub fn state_get_network(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<i32> { let mut error = 0u64; let value = unsafe { llb_State_GetNetwork(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetPlatform`.
pub fn state_get_platform(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_GetPlatform(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_GetSecurity`.
pub fn state_get_security(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<i32> { let mut error = 0u64; let value = unsafe { llb_State_GetSecurity(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_Hostname`.
pub fn state_hostname(self_: u64, v: *mut c_char) -> u64 { unsafe { llb_State_Hostname(self_, v) } }

/// Rust façade for `llb_State_Marshal`.
pub fn state_marshal(self_: u64, ctx: u64, co: *const u64, coLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_Marshal(self_, ctx, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_Network`.
pub fn state_network(self_: u64, n: i32) -> u64 { unsafe { llb_State_Network(self_, n) } }

/// Rust façade for `llb_State_Output`.
pub fn state_output(self_: u64) -> u64 { unsafe { llb_State_Output(self_) } }

/// Rust façade for `llb_State_Platform`.
pub fn state_platform(self_: u64, p: u64) -> u64 { unsafe { llb_State_Platform(self_, p) } }

/// Rust façade for `llb_State_Requires`.
pub fn state_requires(self_: u64, id: *mut c_char, deps: *const u64, depsLen: i64) -> u64 { unsafe { llb_State_Requires(self_, id, deps, depsLen) } }

/// Rust façade for `llb_State_Reset`.
pub fn state_reset(self_: u64, s2: u64) -> u64 { unsafe { llb_State_Reset(self_, s2) } }

/// Rust façade for `llb_State_Run`.
pub fn state_run(self_: u64, ro: *const u64, roLen: i64) -> u64 { unsafe { llb_State_Run(self_, ro, roLen) } }

/// Rust façade for `llb_State_Security`.
pub fn state_security(self_: u64, n: i32) -> u64 { unsafe { llb_State_Security(self_, n) } }

/// Rust façade for `llb_State_SetMarshalDefaults`.
pub fn state_set_marshal_defaults(self_: u64, co: *const u64, coLen: i64) -> u64 { unsafe { llb_State_SetMarshalDefaults(self_, co, coLen) } }

/// Rust façade for `llb_State_User`.
pub fn state_user(self_: u64, v: *mut c_char) -> u64 { unsafe { llb_State_User(self_, v) } }

/// Rust façade for `llb_State_Validate`.
pub fn state_validate(self_: u64, ctx: u64, c: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_Validate(self_, ctx, c, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_Value`.
pub fn state_value(self_: u64, ctx: u64, k: u64, co: *const u64, coLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_Value(self_, ctx, k, co, coLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_With`.
pub fn state_with(self_: u64, so: *const u64, soLen: i64) -> u64 { unsafe { llb_State_With(self_, so, soLen) } }

/// Rust façade for `llb_State_WithCgroupParent`.
pub fn state_with_cgroup_parent(self_: u64, cp: *mut c_char) -> u64 { unsafe { llb_State_WithCgroupParent(self_, cp) } }

/// Rust façade for `llb_State_WithImageConfig`.
pub fn state_with_image_config(self_: u64, c: *const c_void, cLen: i64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_State_WithImageConfig(self_, c, cLen, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_State_WithOutput`.
pub fn state_with_output(self_: u64, o: u64) -> u64 { unsafe { llb_State_WithOutput(self_, o) } }

/// Rust façade for `llb_State_WithValue`.
pub fn state_with_value(self_: u64, k: u64, v: u64) -> u64 { unsafe { llb_State_WithValue(self_, k, v) } }

/// Rust façade for `llb_Vertex_Inputs`.
pub fn vertex_inputs(self_: u64) -> u64 { unsafe { llb_Vertex_Inputs(self_) } }

/// Rust façade for `llb_Vertex_Marshal`.
pub fn vertex_marshal(self_: u64, arg0: u64, arg1: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_Vertex_Marshal(self_, arg0, arg1, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_Vertex_Output`.
pub fn vertex_output(self_: u64) -> u64 { unsafe { llb_Vertex_Output(self_) } }

/// Rust façade for `llb_Vertex_Validate`.
pub fn vertex_validate(self_: u64, arg0: u64, arg1: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_Vertex_Validate(self_, arg0, arg1, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_WithCaps`.
pub fn with_caps(caps: u64) -> u64 { unsafe { llb_WithCaps(caps) } }

/// Rust façade for `llb_WithCustomName`.
pub fn with_custom_name(name: *mut c_char) -> u64 { unsafe { llb_WithCustomName(name) } }

/// Rust façade for `llb_WithCustomNamef`.
pub fn with_custom_namef(name: *mut c_char, a: *const u64, aLen: i64) -> u64 { unsafe { llb_WithCustomNamef(name, a, aLen) } }

/// Rust façade for `llb_WithDescription`.
pub fn with_description(m: u64) -> u64 { unsafe { llb_WithDescription(m) } }

/// Rust façade for `llb_WithExportCache`.
pub fn with_export_cache() -> u64 { unsafe { llb_WithExportCache() } }

/// Rust façade for `llb_WithLinuxResources`.
pub fn with_linux_resources(res: u64) -> u64 { unsafe { llb_WithLinuxResources(res) } }

/// Rust façade for `llb_WithoutDefaultExportCache`.
pub fn without_default_export_cache() -> u64 { unsafe { llb_WithoutDefaultExportCache() } }

/// Rust façade for `llb_WithoutExportCache`.
pub fn without_export_cache() -> u64 { unsafe { llb_WithoutExportCache() } }

//! exec.go: `ExecOp`, run options, mounts, secrets, SSH.
use sys::exec as e;

use crate::state::{Constraints, State};
use crate::support::*;

handle_types!(
    ExecOp,
    ExecState,
    RunOption,
    MountOption,
    TmpfsOption,
    SecretOption,
    SshOption,
    ProxyEnv
);

#[derive(Clone, Copy, Debug)]
pub enum NetMode {
    Sandbox,
    Host,
    None,
}
impl NetMode {
    pub fn raw(self) -> i32 {
        unsafe {
            match self {
                NetMode::Sandbox => e::llb_Get_NetModeSandbox(),
                NetMode::Host => e::llb_Get_NetModeHost(),
                NetMode::None => e::llb_Get_NetModeNone(),
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum SecurityMode {
    Sandbox,
    Insecure,
}
impl SecurityMode {
    pub fn raw(self) -> i32 {
        unsafe {
            match self {
                SecurityMode::Sandbox => e::llb_Get_SecurityModeSandbox(),
                SecurityMode::Insecure => e::llb_Get_SecurityModeInsecure(),
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum CacheSharing {
    Shared,
    Private,
    Locked,
}
impl CacheSharing {
    pub fn raw(self) -> i64 {
        unsafe {
            match self {
                CacheSharing::Shared => e::llb_Get_CacheMountShared(),
                CacheSharing::Private => e::llb_Get_CacheMountPrivate(),
                CacheSharing::Locked => e::llb_Get_CacheMountLocked(),
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum MountContentCache {
    Default,
    On,
    Off,
}
impl MountContentCache {
    pub fn raw(self) -> i64 {
        unsafe {
            match self {
                MountContentCache::Default => e::llb_Get_MountContentCacheDefault(),
                MountContentCache::On => e::llb_Get_MountContentCacheOn(),
                MountContentCache::Off => e::llb_Get_MountContentCacheOff(),
            }
        }
    }
}

pub fn new_exec_op(
    base: &State,
    proxy_env: Option<&ProxyEnv>,
    read_only: bool,
    c_: &Constraints,
) -> Result<ExecOp> {
    ExecOp::wrap(unsafe {
        e::llb_NewExecOp(
            base.id(),
            proxy_env.map_or(0, |p| p.id()),
            read_only,
            c_.id(),
        )
    })
}
vertex_impl!(
    ExecOp,
    e::llb_ExecOp_Output,
    e::llb_ExecOp_Inputs,
    e::llb_ExecOp_Validate,
    e::llb_ExecOp_Marshal
);

impl ExecOp {
    pub fn get_mount(&self, target: &str) -> Result<Option<crate::state::Output>> {
        let t = c(target)?;
        let h = unsafe { e::llb_ExecOp_GetMount(self.id(), cp(&t)) };
        if h == 0 {
            Ok(None)
        } else {
            crate::state::Output::wrap(h).map(Some)
        }
    }
}
impl ExecState {
    pub fn root(&self) -> Result<State> {
        State::wrap(unsafe { e::llb_ExecState_Root(self.id()) })
    }
    pub fn add_mount(&self, target: &str, source: &State, opts: &[MountOption]) -> Result<State> {
        let t = c(target)?;
        let o = ids(opts);
        let (p, n) = sl(&o);
        State::wrap(unsafe { e::llb_ExecState_AddMount(self.id(), cp(&t), source.id(), p, n) })
    }
    pub fn get_mount(&self, target: &str) -> Result<State> {
        let t = c(target)?;
        State::wrap(unsafe { e::llb_ExecState_GetMount(self.id(), cp(&t)) })
    }
}

// ---- run options ----
str_opt!(shlex, RunOption, e::llb_Shlex);
strs_opt!(args, RunOption, e::llb_Args);
const_opt!(readonly_root_fs, RunOption, e::llb_ReadonlyRootFS);
str_opt!(run_with_cgroup_parent, RunOption, e::llb_WithCgroupParent);
pub fn with_proxy(p: &ProxyEnv) -> Result<RunOption> {
    RunOption::wrap(unsafe { e::llb_WithProxy(p.id()) })
}
pub fn run_add_ulimit(name: &str, soft: i64, hard: i64) -> Result<RunOption> {
    let n = c(name)?;
    RunOption::wrap(unsafe { e::llb_AddUlimit(cp(&n), soft, hard) })
}
pub fn add_mount(dest: &str, mount_state: &State, opts: &[MountOption]) -> Result<RunOption> {
    let d = c(dest)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    RunOption::wrap(unsafe { e::llb_AddMount(cp(&d), mount_state.id(), p, n) })
}
pub fn add_secret(dest: &str, opts: &[SecretOption]) -> Result<RunOption> {
    let d = c(dest)?;
    let o = ids(opts);
    let (p, n) = sl(&o);
    RunOption::wrap(unsafe { e::llb_AddSecret(cp(&d), p, n) })
}
pub fn add_ssh_socket(opts: &[SshOption]) -> Result<RunOption> {
    let o = ids(opts);
    let (p, n) = sl(&o);
    RunOption::wrap(unsafe { e::llb_AddSSHSocket(p, n) })
}
// ---- secret / ssh options ----
str_opt!(secret_id, SecretOption, e::llb_SecretID);
bool_opt!(secret_as_env, SecretOption, e::llb_SecretAsEnv);
str_opt!(secret_as_env_name, SecretOption, e::llb_SecretAsEnvName);
const_opt!(secret_optional, SecretOption, e::llb_Get_SecretOptional);
pub fn secret_file_opt(uid: i64, gid: i64, mode: i64) -> Result<SecretOption> {
    SecretOption::wrap(unsafe { e::llb_SecretFileOpt(uid, gid, mode) })
}
str_opt!(ssh_id, SshOption, e::llb_SSHID);
str_opt!(ssh_socket_target, SshOption, e::llb_SSHSocketTarget);
const_opt!(ssh_optional, SshOption, e::llb_Get_SSHOptional);
pub fn ssh_socket_opt(target: &str, uid: i64, gid: i64, mode: i64) -> Result<SshOption> {
    let t = c(target)?;
    SshOption::wrap(unsafe { e::llb_SSHSocketOpt(cp(&t), uid, gid, mode) })
}
// ---- mount options ----
str_opt!(source_path, MountOption, e::llb_SourcePath);
pub fn content_cache(m: MountContentCache) -> Result<MountOption> {
    MountOption::wrap(unsafe { e::llb_ContentCache(m.raw()) })
}
pub fn as_persistent_cache_dir(id: &str, sharing: CacheSharing) -> Result<MountOption> {
    let i = c(id)?;
    MountOption::wrap(unsafe { e::llb_AsPersistentCacheDir(cp(&i), sharing.raw()) })
}
pub fn tmpfs(opts: &[TmpfsOption]) -> Result<MountOption> {
    let o = ids(opts);
    let (p, n) = sl(&o);
    MountOption::wrap(unsafe { e::llb_Tmpfs(p, n) })
}
i64_opt!(tmpfs_size, TmpfsOption, e::llb_TmpfsSize);

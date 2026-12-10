//! state.go: `State`, constraints, platform presets.
use sys::state as s;

use crate::exec::{ExecState, NetMode, RunOption, SecurityMode};
use crate::fileop::FileAction;
use crate::marshal::Definition;
use crate::meta::EnvList;
use crate::r#async::blocking;
use crate::source::{
    GitOption, HttpOption, ImageBlobOption, ImageOption, LocalOption, OciLayoutOption,
};
use crate::support::*;

handle_types!(
    State,
    StateOption,
    Constraints,
    ConstraintsOpt,
    PlatformHandle,
    Output
);
// Go: ConstraintsOpt implements every per-source / run option interface.
convert!(ConstraintsOpt => ImageOption, ImageBlobOption, GitOption, LocalOption, HttpOption, OciLayoutOption, RunOption);

pub type Opts<'a> = &'a [ConstraintsOpt];

/// Construct an OCI platform handle for APIs which require the OCI image-spec
/// representation (for example `llb.Platform` and
/// `imagemetaresolver.WithDefaultPlatform`).
pub fn new_platform(
    os: &str,
    architecture: &str,
    variant: &str,
    os_version: &str,
    os_features: &[String],
) -> Result<PlatformHandle> {
    let (os, architecture, variant, os_version) =
        (c(os)?, c(architecture)?, c(variant)?, c(os_version)?);
    let features = string_slice(os_features)?;
    PlatformHandle::wrap(unsafe {
        sys::platform::llb_NewPlatform(
            cp(&os),
            cp(&architecture),
            cp(&variant),
            cp(&os_version),
            features.id(),
        )
    })
}

pub fn new_state(o: Option<&Output>) -> Result<State> {
    State::wrap(unsafe { s::llb_NewState(o.map_or(0, |o| o.id())) })
}
pub fn new_constraints(co: Opts) -> Result<Constraints> {
    let o = ids(co);
    let (p, n) = sl(&o);
    Constraints::wrap(unsafe { s::llb_NewConstraints(p, n) })
}

impl State {
    pub fn run(&self, ro: &[RunOption]) -> Result<ExecState> {
        let o = ids(ro);
        let (p, n) = sl(&o);
        ExecState::wrap(unsafe { s::llb_State_Run(self.id(), p, n) })
    }
    pub fn file(&self, a: &FileAction, opts: Opts) -> Result<State> {
        let o = ids(opts);
        let (p, n) = sl(&o);
        State::wrap(unsafe { s::llb_State_File(self.id(), a.id(), p, n) })
    }
    pub fn with(&self, so: &[StateOption]) -> Result<State> {
        let o = ids(so);
        let (p, n) = sl(&o);
        State::wrap(unsafe { s::llb_State_With(self.id(), p, n) })
    }
    pub fn add_env(&self, k: &str, v: &str) -> Result<State> {
        let (k, v) = (c(k)?, c(v)?);
        State::wrap(unsafe { s::llb_State_AddEnv(self.id(), cp(&k), cp(&v)) })
    }
    pub fn del_env(&self, k: &str) -> Result<State> {
        let k = c(k)?;
        State::wrap(unsafe { s::llb_State_DelEnv(self.id(), cp(&k)) })
    }
    pub fn dir(&self, d: &str) -> Result<State> {
        let d = c(d)?;
        State::wrap(unsafe { s::llb_State_Dir(self.id(), cp(&d)) })
    }
    pub fn user(&self, u: &str) -> Result<State> {
        let u = c(u)?;
        State::wrap(unsafe { s::llb_State_User(self.id(), cp(&u)) })
    }
    pub fn hostname(&self, h: &str) -> Result<State> {
        let h = c(h)?;
        State::wrap(unsafe { s::llb_State_Hostname(self.id(), cp(&h)) })
    }
    pub fn platform(&self, p: &PlatformHandle) -> Result<State> {
        State::wrap(unsafe { s::llb_State_Platform(self.id(), p.id()) })
    }
    pub fn network(&self, n: NetMode) -> Result<State> {
        State::wrap(unsafe { s::llb_State_Network(self.id(), n.raw()) })
    }
    pub fn security(&self, m: SecurityMode) -> Result<State> {
        State::wrap(unsafe { s::llb_State_Security(self.id(), m.raw()) })
    }
    pub fn add_ulimit(&self, name: &str, soft: i64, hard: i64) -> Result<State> {
        let n = c(name)?;
        State::wrap(unsafe { s::llb_State_AddUlimit(self.id(), cp(&n), soft, hard) })
    }
    pub fn with_cgroup_parent(&self, p: &str) -> Result<State> {
        let p = c(p)?;
        State::wrap(unsafe { s::llb_State_WithCgroupParent(self.id(), cp(&p)) })
    }
    pub fn reset(&self, other: &State) -> Result<State> {
        State::wrap(unsafe { s::llb_State_Reset(self.id(), other.id()) })
    }
    pub fn requires(&self, id: &str, deps: &[State]) -> Result<State> {
        let i = c(id)?;
        let d = ids(deps);
        let (p, n) = sl(&d);
        State::wrap(unsafe { s::llb_State_Requires(self.id(), cp(&i), p, n) })
    }
    pub fn with_image_config(&self, cfg: &[u8]) -> Result<State> {
        let mut err = 0;
        let h = unsafe {
            s::llb_State_WithImageConfig(self.id(), cfg.as_ptr().cast(), cfg.len() as i64, &mut err)
        };
        check(err)?;
        State::wrap(h)
    }
    pub fn output(&self) -> Result<Option<Output>> {
        let h = unsafe { s::llb_State_Output(self.id()) };
        if h == 0 {
            Ok(None)
        } else {
            Output::wrap(h).map(Some)
        }
    }
    pub fn with_output(&self, o: Option<&Output>) -> Result<State> {
        State::wrap(unsafe { s::llb_State_WithOutput(self.id(), o.map_or(0, |o| o.id())) })
    }

    // ---- async: may resolve image configs over the network ----
    pub async fn marshal(&self, co: Opts<'_>) -> Result<Definition> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let h = unsafe { s::llb_State_Marshal(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Definition::wrap(h)
        })
        .await
    }
    pub async fn validate(&self, c_: &Constraints) -> Result<()> {
        let (st, c_) = (self.clone(), c_.clone());
        blocking(move || {
            let ctx = bg()?;
            let mut e = 0;
            unsafe { s::llb_State_Validate(st.id(), ctx.id(), c_.id(), &mut e) };
            check(e)
        })
        .await
    }
    pub async fn get_env(&self, key: &str, co: Opts<'_>) -> Result<Option<String>> {
        let (st, co, key) = (self.clone(), co.to_vec(), c(key)?);
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let (mut found, mut e) = (false, 0);
            let v = unsafe {
                s::llb_State_GetEnv(st.id(), ctx.id(), cp(&key), p, n, &mut found, &mut e)
            };
            check(e)?;
            let v = unsafe { take_string(v) };
            Ok(if found { v } else { None })
        })
        .await
    }
    pub async fn env(&self, co: Opts<'_>) -> Result<EnvList> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let h = unsafe { s::llb_State_Env(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            EnvList::wrap(h)
        })
        .await
    }
    pub async fn get_dir(&self, co: Opts<'_>) -> Result<String> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let v = unsafe { s::llb_State_GetDir(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Ok(unsafe { take_string(v) }.unwrap_or_default())
        })
        .await
    }
    pub async fn get_hostname(&self, co: Opts<'_>) -> Result<String> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let v = unsafe { s::llb_State_GetHostname(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Ok(unsafe { take_string(v) }.unwrap_or_default())
        })
        .await
    }
    pub async fn get_args(&self, co: Opts<'_>) -> Result<Vec<String>> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let h = unsafe { s::llb_State_GetArgs(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Ok(read_string_slice(h))
        })
        .await
    }
    /// Raw Go `pb.NetMode` value.
    pub async fn get_network(&self, co: Opts<'_>) -> Result<i32> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let v = unsafe { s::llb_State_GetNetwork(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Ok(v)
        })
        .await
    }
    /// Raw Go `pb.SecurityMode` value.
    pub async fn get_security(&self, co: Opts<'_>) -> Result<i32> {
        let (st, co) = (self.clone(), co.to_vec());
        blocking(move || {
            let ctx = bg()?;
            let o = ids(&co);
            let (p, n) = sl(&o);
            let mut e = 0;
            let v = unsafe { s::llb_State_GetSecurity(st.id(), ctx.id(), p, n, &mut e) };
            check(e)?;
            Ok(v)
        })
        .await
    }
}

// ---- constraints options ----
const_opt!(ignore_cache, ConstraintsOpt, s::llb_Get_IgnoreCache);
const_opt!(with_export_cache, ConstraintsOpt, s::llb_WithExportCache);
const_opt!(
    without_export_cache,
    ConstraintsOpt,
    s::llb_WithoutExportCache
);
const_opt!(
    without_default_export_cache,
    ConstraintsOpt,
    s::llb_WithoutDefaultExportCache
);
str_opt!(with_custom_name, ConstraintsOpt, s::llb_WithCustomName);
str_opt!(local_unique_id, ConstraintsOpt, s::llb_LocalUniqueID);
str_opt!(cpuset_cpus, ConstraintsOpt, s::llb_CpusetCpus);
str_opt!(cpuset_mems, ConstraintsOpt, s::llb_CpusetMems);
i64_opt!(memory_limit, ConstraintsOpt, s::llb_MemoryLimit);
i64_opt!(memory_swap_limit, ConstraintsOpt, s::llb_MemorySwapLimit);
i64_opt!(cpu_quota, ConstraintsOpt, s::llb_CPUQuota);
pub fn cpu_shares(v: u64) -> Result<ConstraintsOpt> {
    ConstraintsOpt::wrap(unsafe { s::llb_CPUShares(v) })
}
pub fn cpu_period(v: u64) -> Result<ConstraintsOpt> {
    ConstraintsOpt::wrap(unsafe { s::llb_CPUPeriod(v) })
}
pub fn progress_group(id: &str, name: &str, weak: bool) -> Result<ConstraintsOpt> {
    let (i, n) = (c(id)?, c(name)?);
    ConstraintsOpt::wrap(unsafe { s::llb_ProgressGroup(cp(&i), cp(&n), weak) })
}
/// `llb.Platform(p)`; `p` is an OCI platform handle from another ABI package.
pub fn platform(p: &PlatformHandle) -> Result<ConstraintsOpt> {
    ConstraintsOpt::wrap(unsafe { s::llb_Platform(p.id()) })
}
// platform presets (Go package vars of type ConstraintsOpt)
const_opt!(linux_amd64, ConstraintsOpt, s::llb_Get_LinuxAmd64);
const_opt!(linux_arm64, ConstraintsOpt, s::llb_Get_LinuxArm64);
const_opt!(linux_arm, ConstraintsOpt, s::llb_Get_LinuxArm);
const_opt!(linux_armhf, ConstraintsOpt, s::llb_Get_LinuxArmhf);
const_opt!(linux_armel, ConstraintsOpt, s::llb_Get_LinuxArmel);
const_opt!(linux_s390x, ConstraintsOpt, s::llb_Get_LinuxS390x);
const_opt!(linux_ppc64, ConstraintsOpt, s::llb_Get_LinuxPpc64);
const_opt!(linux_ppc64le, ConstraintsOpt, s::llb_Get_LinuxPpc64le);
const_opt!(linux_riscv64, ConstraintsOpt, s::llb_Get_LinuxRiscv64);
const_opt!(darwin, ConstraintsOpt, s::llb_Get_Darwin);
const_opt!(windows, ConstraintsOpt, s::llb_Get_Windows);

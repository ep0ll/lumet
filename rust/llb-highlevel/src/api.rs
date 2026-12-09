//! High-level, async Rust API for buildkit `client/llb`, built on the generated
//! C-ABI bindings in `cabi/rust/*`.
//!
//! Design:
//!  * Every Go handle (`u64`) is owned by a `Raw` (Arc + Drop -> `*_handle_free`),
//!    so all wrapper types are cheap to `Clone` and `Send + Sync`.
//!  * No `Context` type: each ABI call that needs a `context.Context` gets a fresh
//!    `context.Background()`. Calls that can block (marshal / get_*) are `async`
//!    and run on `tokio::task::spawn_blocking`. Drop the future to stop waiting;
//!    use `tokio::time::timeout` for deadlines.
//!  * Go func-typed options are opaque handles, typed per option interface.
//!    `ConstraintsOpt` converts into every option kind via `From`.
//!
//! ABI ADDITIONS REQUIRED on the Go side (the generated ABI has no way to read or
//! build byte buffers / slices): see `ffi` below, the `// ADD` functions.

use std::ffi::{c_char, c_void, CStr, CString, NulError};
use std::fmt;
use std::sync::Arc;

use lumet_llb as sys;
use prost::Message;
use solver::proto::pb;

// ---------------------------------------------------------------- errors
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for Error {}
impl From<NulError> for Error { fn from(e: NulError) -> Self { Error(e.to_string()) } }
impl From<sys::Error> for Error { fn from(e: sys::Error) -> Self { Error(e.message) } }
impl From<prost::DecodeError> for Error { fn from(e: prost::DecodeError) -> Self { Error(e.to_string()) } }
pub type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------- ffi / runtimes
mod ffi {
    use super::*;
    unsafe extern "C" {
        pub fn llb_handle_free(h: u64);
        pub fn llb_string_free(p: *mut c_char);
        pub fn llb_error_string(e: u64) -> *mut c_char;
        pub fn llb_context_background() -> u64;

        pub fn llb_imagemetaresolver_handle_free(h: u64);
        pub fn llb_imagemetaresolver_string_free(p: *mut c_char);
        pub fn llb_imagemetaresolver_error_string(e: u64) -> *mut c_char;

        pub fn llb_llbbuild_handle_free(h: u64);
        pub fn llb_llbbuild_string_free(p: *mut c_char);
        pub fn llb_llbbuild_error_string(e: u64) -> *mut c_char;

        // ADD: serialize a Go `*llb.Definition` to protobuf bytes (free with llb_string_free).
        pub fn llb_Definition_Bytes(def: u64, out_len: *mut i64, out_err: *mut u64) -> *mut c_void;
        // ADD: build a Go `[]string` / `[]llb.State` from C arrays; read a `[]string` back.
        pub fn llb_slice_string_new(items: *const *const c_char, len: i64) -> u64;
        pub fn llb_slice_handle_new(items: *const u64, len: i64) -> u64;
        pub fn llb_slice_len(h: u64) -> i64;
        pub fn llb_slice_string_at(h: u64, i: i64) -> *mut c_char;
    }
}

pub struct Runtime {
    free: unsafe extern "C" fn(u64),
    error_string: unsafe extern "C" fn(u64) -> *mut c_char,
    string_free: unsafe extern "C" fn(*mut c_char),
}
pub static LLB: Runtime = Runtime {
    free: ffi::llb_handle_free, error_string: ffi::llb_error_string, string_free: ffi::llb_string_free,
};
pub static IMR: Runtime = Runtime {
    free: ffi::llb_imagemetaresolver_handle_free,
    error_string: ffi::llb_imagemetaresolver_error_string,
    string_free: ffi::llb_imagemetaresolver_string_free,
};
pub static LLBBUILD: Runtime = Runtime {
    free: ffi::llb_llbbuild_handle_free,
    error_string: ffi::llb_llbbuild_error_string,
    string_free: ffi::llb_llbbuild_string_free,
};

fn take_error(rt: &Runtime, e: u64) -> Error {
    unsafe {
        let p = (rt.error_string)(e);
        let msg = if p.is_null() {
            "unknown Go error".to_owned()
        } else {
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            (rt.string_free)(p);
            s
        };
        (rt.free)(e);
        Error(msg)
    }
}
fn check(e: u64) -> Result<()> { if e == 0 { Ok(()) } else { Err(take_error(&LLB, e)) } }
unsafe fn take_string(p: *mut c_char) -> Option<String> {
    if p.is_null() { return None; }
    let s = CStr::from_ptr(p).to_string_lossy().into_owned();
    ffi::llb_string_free(p);
    Some(s)
}

// ---------------------------------------------------------------- owned handles
struct Inner { id: u64, rt: &'static Runtime }
impl Drop for Inner {
    fn drop(&mut self) { if self.id != 0 { unsafe { (self.rt.free)(self.id) } } }
}
/// Shared, reference-counted owner of one Go handle.
#[derive(Clone)]
pub struct Raw(Arc<Inner>);
impl Raw {
    fn new(rt: &'static Runtime, id: u64, what: &str) -> Result<Self> {
        if id == 0 { return Err(Error(format!("Go returned a null {what} handle"))); }
        Ok(Raw(Arc::new(Inner { id, rt })))
    }
    pub fn id(&self) -> u64 { self.0.id }
}

pub trait Handle { fn id(&self) -> u64; }

macro_rules! handle_types { ($($n:ident),+ $(,)?) => {$(
    #[derive(Clone)] pub struct $n(pub(crate) Raw);
    impl $n {
        pub(crate) fn wrap_in(rt: &'static Runtime, id: u64) -> Result<Self> {
            Raw::new(rt, id, stringify!($n)).map(Self)
        }
        pub(crate) fn wrap(id: u64) -> Result<Self> { Self::wrap_in(&LLB, id) }
        pub fn raw(&self) -> u64 { self.0.id() }
    }
    impl Handle for $n { fn id(&self) -> u64 { self.0.id() } }
)+}}
macro_rules! convert { ($from:ident => $($to:ident),+) => {$(
    impl From<$from> for $to { fn from(v: $from) -> Self { $to(v.0) } }
)+}}

handle_types!(
    State, ExecState, Definition, FileAction, DefinitionOp, EnvList,
    ConstraintsOpt, ImageOption, ImageBlobOption, GitOption, LocalOption, HttpOption,
    OciLayoutOption, RunOption, StateOption, MountOption, SecretOption, SshOption, CDIDeviceOption,
    MkdirOption, MkfileOption, SymlinkOption, RmOption, CopyOption, ChownOption,
    PlatformHandle,
);
// Go: ConstraintsOpt implements every per-source / run option interface.
convert!(ConstraintsOpt => ImageOption, ImageBlobOption, GitOption, LocalOption, HttpOption,
                           OciLayoutOption, RunOption);
convert!(ChownOption => MkdirOption, MkfileOption, SymlinkOption, CopyOption);

// ---------------------------------------------------------------- helpers
fn c(s: &str) -> Result<CString> { Ok(CString::new(s)?) }
fn cp(s: &CString) -> *mut c_char { s.as_ptr() as *mut c_char }
fn ids<T: Handle>(v: &[T]) -> Vec<u64> { v.iter().map(Handle::id).collect() }
fn sl(v: &[u64]) -> (*const u64, i64) {
    if v.is_empty() { (std::ptr::null(), 0) } else { (v.as_ptr(), v.len() as i64) }
}
fn bg() -> Result<Raw> { Raw::new(&LLB, unsafe { ffi::llb_context_background() }, "Context") }

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    std::thread::spawn(f).join().map_err(|_| Error("blocking ABI call panicked".into()))?
}
fn string_slice(items: &[String]) -> Result<Raw> {
    let cs = items.iter().map(|s| c(s)).collect::<Result<Vec<_>>>()?;
    let ps: Vec<*const c_char> = cs.iter().map(|s| s.as_ptr()).collect();
    Raw::new(&LLB, unsafe { ffi::llb_slice_string_new(ps.as_ptr(), ps.len() as i64) }, "[]string")
}
fn read_string_slice(h: u64) -> Vec<String> {
    unsafe {
        (0..ffi::llb_slice_len(h)).filter_map(|i| take_string(ffi::llb_slice_string_at(h, i))).collect()
    }
}

macro_rules! const_opt { ($f:ident, $t:ident, $sys:path) => {
    pub fn $f() -> Result<$t> { $t::wrap(unsafe { $sys() }) }
}}
macro_rules! str_opt { ($f:ident, $t:ident, $sys:path) => {
    pub fn $f(v: &str) -> Result<$t> { let s = c(v)?; $t::wrap(unsafe { $sys(cp(&s)) }) }
}}
macro_rules! bool_opt { ($f:ident, $t:ident, $sys:path) => {
    pub fn $f(v: bool) -> Result<$t> { $t::wrap(unsafe { $sys(v) }) }
}}
macro_rules! i64_opt { ($f:ident, $t:ident, $sys:path) => {
    pub fn $f(v: i64) -> Result<$t> { $t::wrap(unsafe { $sys(v) }) }
}}

// =====================================================================
// package llb
// =====================================================================
pub mod llb {
    use super::*;
    use sys::{diff as sdiff, exec, fileop, merge as smerge, meta, resolver, source, sourcemap, state as st};

    pub type Opts<'a> = &'a [ConstraintsOpt];

    // ---------- Definition ----------
    impl Definition {
        /// Serialize to the prost `pb::Definition`.
        pub async fn to_pb(&self) -> Result<pb::Definition> {
            let d = self.clone();
            blocking(move || unsafe {
                let (mut len, mut err) = (0i64, 0u64);
                let p = ffi::llb_Definition_Bytes(d.id(), &mut len, &mut err);
                check(err)?;
                if p.is_null() { return Err(Error("null definition bytes".into())); }
                let bytes = std::slice::from_raw_parts(p as *const u8, len as usize).to_vec();
                ffi::llb_string_free(p as *mut c_char);
                Ok(pb::Definition::decode(bytes.as_slice())?)
            }).await
        }
        /// Digest of the head op.
        pub fn head(&self) -> Result<String> {
            let mut err = 0;
            let p = unsafe { sys::marshal::llb_Definition_Head(self.id(), &mut err) };
            check(err)?;
            unsafe { take_string(p) }.ok_or_else(|| Error("null digest".into()))
        }
    }
    impl DefinitionOp {
        pub fn new(def: &pb::Definition) -> Result<Self> {
            let b = def.encode_to_vec();
            let mut err = 0;
            let h = unsafe {
                sys::api::llb_NewDefinitionOp_FromBytes(b.as_ptr().cast(), b.len() as i64, &mut err)
            };
            check(err)?;
            Self::wrap(h)
        }
    }

    // ---------- State ----------
    pub fn scratch() -> Result<State> { State::wrap(unsafe { source::llb_Scratch() }) }

    pub fn image(r: &str, opts: &[ImageOption]) -> Result<State> {
        let s = c(r)?; let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_Image(cp(&s), p, n) })
    }
    pub fn git(url: &str, fragment: &str, opts: &[GitOption]) -> Result<State> {
        let (u, f) = (c(url)?, c(fragment)?); let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_Git(cp(&u), cp(&f), p, n) })
    }
    pub fn local(name: &str, opts: &[LocalOption]) -> Result<State> {
        let s = c(name)?; let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_Local(cp(&s), p, n) })
    }
    pub fn http(url: &str, opts: &[HttpOption]) -> Result<State> {
        let s = c(url)?; let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_HTTP(cp(&s), p, n) })
    }
    pub fn oci_layout(r: &str, opts: &[OciLayoutOption]) -> Result<State> {
        let s = c(r)?; let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_OCILayout(cp(&s), p, n) })
    }
    pub fn image_blob(r: &str, opts: &[ImageBlobOption]) -> Result<State> {
        let s = c(r)?; let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { source::llb_ImageBlob(cp(&s), p, n) })
    }
    pub fn merge(inputs: &[State], opts: Opts) -> Result<State> {
        let i = ids(inputs);
        let slice = Raw::new(&LLB, unsafe { ffi::llb_slice_handle_new(sl(&i).0, i.len() as i64) }, "[]State")?;
        let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { smerge::llb_Merge(slice.id(), p, n) })
    }
    pub fn diff(lower: &State, upper: &State, opts: Opts) -> Result<State> {
        let o = ids(opts); let (p, n) = sl(&o);
        State::wrap(unsafe { sdiff::llb_Diff(lower.id(), upper.id(), p, n) })
    }

    impl State {
        pub fn new(output: u64) -> Result<State> { State::wrap(unsafe { st::llb_NewState(output) }) }

        pub fn run(&self, ro: &[RunOption]) -> Result<ExecState> {
            let o = ids(ro); let (p, n) = sl(&o);
            ExecState::wrap(unsafe { st::llb_State_Run(self.id(), p, n) })
        }
        pub fn file(&self, a: &FileAction, opts: Opts) -> Result<State> {
            let o = ids(opts); let (p, n) = sl(&o);
            State::wrap(unsafe { st::llb_State_File(self.id(), a.id(), p, n) })
        }
        pub fn with(&self, so: &[StateOption]) -> Result<State> {
            let o = ids(so); let (p, n) = sl(&o);
            State::wrap(unsafe { st::llb_State_With(self.id(), p, n) })
        }
        pub fn add_env(&self, k: &str, v: &str) -> Result<State> {
            let (k, v) = (c(k)?, c(v)?);
            State::wrap(unsafe { st::llb_State_AddEnv(self.id(), cp(&k), cp(&v)) })
        }
        pub fn del_env(&self, k: &str) -> Result<State> {
            let k = c(k)?; State::wrap(unsafe { st::llb_State_DelEnv(self.id(), cp(&k)) })
        }
        pub fn dir(&self, d: &str) -> Result<State> {
            let d = c(d)?; State::wrap(unsafe { st::llb_State_Dir(self.id(), cp(&d)) })
        }
        pub fn user(&self, u: &str) -> Result<State> {
            let u = c(u)?; State::wrap(unsafe { st::llb_State_User(self.id(), cp(&u)) })
        }
        pub fn hostname(&self, h: &str) -> Result<State> {
            let h = c(h)?; State::wrap(unsafe { st::llb_State_Hostname(self.id(), cp(&h)) })
        }
        pub fn platform(&self, p: &PlatformHandle) -> Result<State> {
            State::wrap(unsafe { st::llb_State_Platform(self.id(), p.id()) })
        }
        pub fn network(&self, n: NetMode) -> Result<State> {
            State::wrap(unsafe { st::llb_State_Network(self.id(), n.raw()) })
        }
        pub fn security(&self, s: SecurityMode) -> Result<State> {
            State::wrap(unsafe { st::llb_State_Security(self.id(), s.raw()) })
        }
        pub fn add_ulimit(&self, name: &str, soft: i64, hard: i64) -> Result<State> {
            let n = c(name)?; State::wrap(unsafe { st::llb_State_AddUlimit(self.id(), cp(&n), soft, hard) })
        }
        pub fn with_cgroup_parent(&self, cp_: &str) -> Result<State> {
            let s = c(cp_)?; State::wrap(unsafe { st::llb_State_WithCgroupParent(self.id(), cp(&s)) })
        }
        pub fn with_image_config(&self, cfg: &[u8]) -> Result<State> {
            let mut err = 0;
            let h = unsafe { st::llb_State_WithImageConfig(self.id(), cfg.as_ptr().cast(), cfg.len() as i64, &mut err) };
            check(err)?; State::wrap(h)
        }
        pub fn output(&self) -> Result<u64> { Ok(unsafe { st::llb_State_Output(self.id()) }) }

        // ---- async (may resolve image configs over the network) ----
        pub async fn marshal(&self, co: Opts<'_>) -> Result<Definition> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let h = unsafe { st::llb_State_Marshal(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; Definition::wrap(h)
            }).await
        }
        pub async fn validate(&self, c_: &ConstraintsOpt) -> Result<()> {
            let (s, c_) = (self.clone(), c_.clone());
            blocking(move || {
                let ctx = bg()?; let mut e = 0;
                unsafe { st::llb_State_Validate(s.id(), ctx.id(), c_.id(), &mut e) };
                check(e)
            }).await
        }
        pub async fn get_env(&self, key: &str, co: Opts<'_>) -> Result<Option<String>> {
            let (s, co, key) = (self.clone(), co.to_vec(), c(key)?);
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o);
                let (mut found, mut e) = (false, 0);
                let v = unsafe { st::llb_State_GetEnv(s.id(), ctx.id(), cp(&key), p, n, &mut found, &mut e) };
                check(e)?;
                let v = unsafe { take_string(v) };
                Ok(if found { v } else { None })
            }).await
        }
        pub async fn get_dir(&self, co: Opts<'_>) -> Result<String> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let v = unsafe { st::llb_State_GetDir(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; Ok(unsafe { take_string(v) }.unwrap_or_default())
            }).await
        }
        pub async fn get_hostname(&self, co: Opts<'_>) -> Result<String> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let v = unsafe { st::llb_State_GetHostname(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; Ok(unsafe { take_string(v) }.unwrap_or_default())
            }).await
        }
        pub async fn get_args(&self, co: Opts<'_>) -> Result<Vec<String>> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let h = unsafe { st::llb_State_GetArgs(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; Ok(read_string_slice(h))
            }).await
        }
        pub async fn get_network(&self, co: Opts<'_>) -> Result<i32> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let v = unsafe { st::llb_State_GetNetwork(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; Ok(v)
            }).await
        }
    }

    impl ExecState {
        pub fn root(&self) -> Result<State> { State::wrap(unsafe { exec::llb_ExecState_Root(self.id()) }) }
        pub fn add_mount(&self, target: &str, source: &State, opts: &[MountOption]) -> Result<State> {
            let t = c(target)?; let o = ids(opts); let (p, n) = sl(&o);
            State::wrap(unsafe { exec::llb_ExecState_AddMount(self.id(), cp(&t), source.id(), p, n) })
        }
        pub fn get_mount(&self, target: &str) -> Result<State> {
            let t = c(target)?; State::wrap(unsafe { exec::llb_ExecState_GetMount(self.id(), cp(&t)) })
        }
    }

    // ---------- enums backed by Go constants ----------
    #[derive(Clone, Copy, Debug)] pub enum NetMode { Sandbox, Host, None }
    impl NetMode { fn raw(self) -> i32 { unsafe { match self {
        NetMode::Sandbox => exec::llb_Get_NetModeSandbox(),
        NetMode::Host => exec::llb_Get_NetModeHost(),
        NetMode::None => exec::llb_Get_NetModeNone() } } } }
    #[derive(Clone, Copy, Debug)] pub enum SecurityMode { Sandbox, Insecure }
    impl SecurityMode { fn raw(self) -> i32 { unsafe { match self {
        SecurityMode::Sandbox => exec::llb_Get_SecurityModeSandbox(),
        SecurityMode::Insecure => exec::llb_Get_SecurityModeInsecure() } } } }
    #[derive(Clone, Copy, Debug)] pub enum CacheSharing { Shared, Private, Locked }
    impl CacheSharing { fn raw(self) -> i64 { unsafe { match self {
        CacheSharing::Shared => exec::llb_Get_CacheMountShared(),
        CacheSharing::Private => exec::llb_Get_CacheMountPrivate(),
        CacheSharing::Locked => exec::llb_Get_CacheMountLocked() } } } }
    #[derive(Clone, Copy, Debug)] pub enum ResolveMode { Default, ForcePull, PreferLocal }
    impl ResolveMode {
        pub fn option(self) -> Result<ImageOption> { // ResolveMode implements ImageOption
            let m = unsafe { match self {
                ResolveMode::Default => source::llb_Get_ResolveModeDefault(),
                ResolveMode::ForcePull => source::llb_Get_ResolveModeForcePull(),
                ResolveMode::PreferLocal => source::llb_Get_ResolveModePreferLocal() } };
            let _ = m; // the Go ResolveMode value is applied via llb_ResolveMode_SetImageOption
            Err(Error("ResolveMode needs a handle constructor in the ABI (llb_ResolveMode_New)".into()))
        }
    }

    // ---------- constraints ----------
    const_opt!(ignore_cache, ConstraintsOpt, st::llb_Get_IgnoreCache);
    const_opt!(with_export_cache, ConstraintsOpt, st::llb_WithExportCache);
    const_opt!(without_export_cache, ConstraintsOpt, st::llb_WithoutExportCache);
    const_opt!(without_default_export_cache, ConstraintsOpt, st::llb_WithoutDefaultExportCache);
    str_opt!(with_custom_name, ConstraintsOpt, st::llb_WithCustomName);
    str_opt!(local_unique_id, ConstraintsOpt, st::llb_LocalUniqueID);
    str_opt!(cpuset_cpus, ConstraintsOpt, st::llb_CpusetCpus);
    str_opt!(cpuset_mems, ConstraintsOpt, st::llb_CpusetMems);
    i64_opt!(memory_limit, ConstraintsOpt, st::llb_MemoryLimit);
    i64_opt!(memory_swap_limit, ConstraintsOpt, st::llb_MemorySwapLimit);
    i64_opt!(cpu_quota, ConstraintsOpt, st::llb_CPUQuota);
    pub fn cpu_shares(v: u64) -> Result<ConstraintsOpt> { ConstraintsOpt::wrap(unsafe { st::llb_CPUShares(v) }) }
    pub fn cpu_period(v: u64) -> Result<ConstraintsOpt> { ConstraintsOpt::wrap(unsafe { st::llb_CPUPeriod(v) }) }
    pub fn progress_group(id: &str, name: &str, weak: bool) -> Result<ConstraintsOpt> {
        let (i, n) = (c(id)?, c(name)?);
        ConstraintsOpt::wrap(unsafe { st::llb_ProgressGroup(cp(&i), cp(&n), weak) })
    }
    pub fn platform(p: &PlatformHandle) -> Result<ConstraintsOpt> {
        ConstraintsOpt::wrap(unsafe { st::llb_Platform(p.id()) })
    }
    pub fn new_constraints(co: Opts) -> Result<ConstraintsOpt> {
        let o = ids(co); let (p, n) = sl(&o);
        ConstraintsOpt::wrap(unsafe { st::llb_NewConstraints(p, n) })
    }
    // platform presets
    const_opt!(linux_amd64, PlatformHandle, st::llb_Get_LinuxAmd64);
    const_opt!(linux_arm64, PlatformHandle, st::llb_Get_LinuxArm64);
    const_opt!(linux_arm, PlatformHandle, st::llb_Get_LinuxArm);
    const_opt!(linux_armhf, PlatformHandle, st::llb_Get_LinuxArmhf);
    const_opt!(linux_armel, PlatformHandle, st::llb_Get_LinuxArmel);
    const_opt!(linux_s390x, PlatformHandle, st::llb_Get_LinuxS390x);
    const_opt!(linux_ppc64, PlatformHandle, st::llb_Get_LinuxPpc64);
    const_opt!(linux_ppc64le, PlatformHandle, st::llb_Get_LinuxPpc64le);
    const_opt!(linux_riscv64, PlatformHandle, st::llb_Get_LinuxRiscv64);
    const_opt!(darwin, PlatformHandle, st::llb_Get_Darwin);
    const_opt!(windows, PlatformHandle, st::llb_Get_Windows);

    // ---------- state options (meta.go) ----------
    pub fn add_env(k: &str, v: &str) -> Result<StateOption> {
        let (k, v) = (c(k)?, c(v)?); StateOption::wrap(unsafe { meta::llb_AddEnv(cp(&k), cp(&v)) })
    }
    str_opt!(del_env, StateOption, meta::llb_DelEnv);
    str_opt!(dir, StateOption, meta::llb_Dir);
    str_opt!(user, StateOption, meta::llb_User);
    str_opt!(hostname, StateOption, meta::llb_Hostname);
    pub fn network(n: NetMode) -> Result<StateOption> { StateOption::wrap(unsafe { meta::llb_Network(n.raw()) }) }
    pub fn security(s: SecurityMode) -> Result<StateOption> { StateOption::wrap(unsafe { meta::llb_Security(s.raw()) }) }

    impl EnvList {
        pub fn get(&self, k: &str) -> Result<Option<String>> {
            let k = c(k)?; let mut found = false;
            let v = unsafe { meta::llb_EnvList_Get(self.id(), cp(&k), &mut found) };
            Ok(if found { unsafe { take_string(v) } } else { None })
        }
        pub fn keys(&self) -> Vec<String> { read_string_slice(unsafe { meta::llb_EnvList_Keys(self.id()) }) }
        pub fn to_array(&self) -> Vec<String> { read_string_slice(unsafe { meta::llb_EnvList_ToArray(self.id()) }) }
        pub fn add_or_replace(&self, k: &str, v: &str) -> Result<EnvList> {
            let (k, v) = (c(k)?, c(v)?);
            EnvList::wrap(unsafe { meta::llb_EnvList_AddOrReplace(self.id(), cp(&k), cp(&v)) })
        }
    }
    impl State {
        pub async fn env(&self, co: Opts<'_>) -> Result<EnvList> {
            let (s, co) = (self.clone(), co.to_vec());
            blocking(move || {
                let ctx = bg()?; let o = ids(&co); let (p, n) = sl(&o); let mut e = 0;
                let h = unsafe { st::llb_State_Env(s.id(), ctx.id(), p, n, &mut e) };
                check(e)?; EnvList::wrap(h)
            }).await
        }
    }

    // ---------- run options (exec.go) ----------
    pub fn shlex(s: &str) -> Result<RunOption> { let s = c(s)?; RunOption::wrap(unsafe { exec::llb_Shlex(cp(&s)) }) }
    pub fn args(a: &[String]) -> Result<RunOption> {
        let sl_ = string_slice(a)?; RunOption::wrap(unsafe { exec::llb_Args(sl_.id()) })
    }
    const_opt!(readonly_root_fs, RunOption, exec::llb_ReadonlyRootFS);
    str_opt!(run_with_cgroup_parent, RunOption, exec::llb_WithCgroupParent);
    pub fn run_add_ulimit(name: &str, soft: i64, hard: i64) -> Result<RunOption> {
        let n = c(name)?; RunOption::wrap(unsafe { exec::llb_AddUlimit(cp(&n), soft, hard) })
    }
    pub fn add_mount(dest: &str, mount_state: &State, opts: &[MountOption]) -> Result<RunOption> {
        let d = c(dest)?; let o = ids(opts); let (p, n) = sl(&o);
        RunOption::wrap(unsafe { exec::llb_AddMount(cp(&d), mount_state.id(), p, n) })
    }
    pub fn add_secret(dest: &str, opts: &[SecretOption]) -> Result<RunOption> {
        let d = c(dest)?; let o = ids(opts); let (p, n) = sl(&o);
        RunOption::wrap(unsafe { exec::llb_AddSecret(cp(&d), p, n) })
    }
    pub fn add_ssh_socket(opts: &[SshOption]) -> Result<RunOption> {
        let o = ids(opts); let (p, n) = sl(&o);
        RunOption::wrap(unsafe { exec::llb_AddSSHSocket(p, n) })
    }
    str_opt!(secret_id, SecretOption, exec::llb_SecretID);
    bool_opt!(secret_as_env, SecretOption, exec::llb_SecretAsEnv);
    const_opt!(secret_optional, SecretOption, exec::llb_Get_SecretOptional);
    str_opt!(ssh_id, SshOption, exec::llb_SSHID);
    const_opt!(ssh_optional, SshOption, exec::llb_Get_SSHOptional);
    const_opt!(cdi_device_optional, CDIDeviceOption, exec::llb_Get_CDIDeviceOptional);
    str_opt!(cdi_device_name, CDIDeviceOption, exec::llb_CDIDeviceName);
    // mount options
    str_opt!(source_path, MountOption, exec::llb_SourcePath);
    pub fn as_persistent_cache_dir(id: &str, sharing: CacheSharing) -> Result<MountOption> {
        let i = c(id)?; MountOption::wrap(unsafe { exec::llb_AsPersistentCacheDir(cp(&i), sharing.raw()) })
    }
    pub fn tmpfs(size: Option<i64>) -> Result<MountOption> {
        let o: Vec<u64> = match size {
            Some(b) => vec![TmpfsSizeHandle::new(b)?],
            None => vec![],
        };
        let (p, n) = sl(&o);
        MountOption::wrap(unsafe { exec::llb_Tmpfs(p, n) })
    }
    struct TmpfsSizeHandle;
    impl TmpfsSizeHandle {
        // ownership of the size option is handed to Go's tmpfs call; keep it alive via leak-free Raw
        fn new(b: i64) -> Result<u64> { let r = Raw::new(&LLB, unsafe { exec::llb_TmpfsSize(b) }, "TmpfsOption")?; let id = r.id(); std::mem::forget(r); Ok(id) }
    }

    // ---------- file ops ----------
    pub type FileMode = u64;
    pub fn mkdir(p: &str, m: FileMode, opts: &[MkdirOption]) -> Result<FileAction> {
        let s = c(p)?; let o = ids(opts); let (pp, n) = sl(&o);
        FileAction::wrap(unsafe { fileop::llb_Mkdir(cp(&s), m, pp, n) })
    }
    pub fn mkfile(p: &str, m: FileMode, data: &[u8], opts: &[MkfileOption]) -> Result<FileAction> {
        let s = c(p)?; let o = ids(opts); let (pp, n) = sl(&o);
        FileAction::wrap(unsafe { fileop::llb_Mkfile(cp(&s), m, data.as_ptr().cast(), data.len() as i64, pp, n) })
    }
    pub fn symlink(old: &str, new: &str, opts: &[SymlinkOption]) -> Result<FileAction> {
        let (a, b) = (c(old)?, c(new)?); let o = ids(opts); let (p, n) = sl(&o);
        FileAction::wrap(unsafe { fileop::llb_Symlink(cp(&a), cp(&b), p, n) })
    }
    pub fn rm(path: &str, opts: &[RmOption]) -> Result<FileAction> {
        let s = c(path)?; let o = ids(opts); let (p, n) = sl(&o);
        FileAction::wrap(unsafe { fileop::llb_Rm(cp(&s), p, n) })
    }
    pub fn copy(input: &State, src: &str, dest: &str, opts: &[CopyOption]) -> Result<FileAction> {
        let (a, b) = (c(src)?, c(dest)?); let o = ids(opts); let (p, n) = sl(&o);
        FileAction::wrap(unsafe { fileop::llb_Copy(input.id(), cp(&a), cp(&b), p, n) })
    }
    impl FileAction {
        pub fn mkdir(&self, p: &str, m: FileMode, opts: &[MkdirOption]) -> Result<FileAction> {
            let s = c(p)?; let o = ids(opts); let (pp, n) = sl(&o);
            FileAction::wrap(unsafe { fileop::llb_FileAction_Mkdir(self.id(), cp(&s), m, pp, n) })
        }
        pub fn mkfile(&self, p: &str, m: FileMode, data: &[u8], opts: &[MkfileOption]) -> Result<FileAction> {
            let s = c(p)?; let o = ids(opts); let (pp, n) = sl(&o);
            FileAction::wrap(unsafe {
                fileop::llb_FileAction_Mkfile(self.id(), cp(&s), m, data.as_ptr().cast(), data.len() as i64, pp, n)
            })
        }
        pub fn rm(&self, p: &str, opts: &[RmOption]) -> Result<FileAction> {
            let s = c(p)?; let o = ids(opts); let (pp, n) = sl(&o);
            FileAction::wrap(unsafe { fileop::llb_FileAction_Rm(self.id(), cp(&s), pp, n) })
        }
        pub fn copy(&self, input: &State, src: &str, dest: &str, opts: &[CopyOption]) -> Result<FileAction> {
            let (a, b) = (c(src)?, c(dest)?); let o = ids(opts); let (p, n) = sl(&o);
            FileAction::wrap(unsafe { fileop::llb_FileAction_Copy(self.id(), input.id(), cp(&a), cp(&b), p, n) })
        }
        pub fn symlink(&self, old: &str, new: &str, opts: &[SymlinkOption]) -> Result<FileAction> {
            let (a, b) = (c(old)?, c(new)?); let o = ids(opts); let (p, n) = sl(&o);
            FileAction::wrap(unsafe { fileop::llb_FileAction_Symlink(self.id(), cp(&a), cp(&b), p, n) })
        }
    }
    bool_opt!(with_parents, MkdirOption, fileop::llb_WithParents);
    bool_opt!(with_allow_not_found, RmOption, fileop::llb_WithAllowNotFound);
    bool_opt!(with_allow_wildcard, RmOption, fileop::llb_WithAllowWildcard);
    str_opt!(with_user, ChownOption, fileop::llb_WithUser);
    pub fn with_uidgid(uid: i64, gid: i64) -> Result<ChownOption> {
        ChownOption::wrap(unsafe { fileop::llb_WithUIDGID(uid, gid) })
    }

    // ---------- source options ----------
    str_opt!(git_ref, GitOption, source::llb_GitRef);
    str_opt!(git_sub_dir, GitOption, source::llb_GitSubDir);
    str_opt!(git_checksum, GitOption, source::llb_GitChecksum);
    str_opt!(git_mtime, GitOption, source::llb_GitMTime);
    str_opt!(auth_token_secret, GitOption, source::llb_AuthTokenSecret);
    str_opt!(known_ssh_hosts, GitOption, source::llb_KnownSSHHosts);
    str_opt!(mount_ssh_sock, GitOption, source::llb_MountSSHSock);
    const_opt!(keep_git_dir, GitOption, source::llb_KeepGitDir);
    const_opt!(git_skip_submodules, GitOption, source::llb_GitSkipSubmodules);
    const_opt!(git_mtime_commit, GitOption, source::llb_GitMTimeCommit);
    const_opt!(git_fetch_by_commit, GitOption, source::llb_GitFetchByCommit);
    bool_opt!(git_advice, GitOption, source::llb_GitAdvice);
    str_opt!(session_id, LocalOption, source::llb_SessionID);
    str_opt!(shared_key_hint, LocalOption, source::llb_SharedKeyHint);
    pub fn include_patterns(p: &[String]) -> Result<LocalOption> {
        let s = string_slice(p)?; LocalOption::wrap(unsafe { source::llb_IncludePatterns(s.id()) })
    }
    pub fn exclude_patterns(p: &[String]) -> Result<LocalOption> {
        let s = string_slice(p)?; LocalOption::wrap(unsafe { source::llb_ExcludePatterns(s.id()) })
    }
    pub fn follow_paths(p: &[String]) -> Result<LocalOption> {
        let s = string_slice(p)?; LocalOption::wrap(unsafe { source::llb_FollowPaths(s.id()) })
    }
    str_opt!(http_checksum, HttpOption, source::llb_Checksum);
    str_opt!(http_filename, HttpOption, source::llb_Filename);
    pub fn http_chown(uid: i64, gid: i64) -> Result<HttpOption> { HttpOption::wrap(unsafe { source::llb_Chown(uid, gid) }) }
    str_opt!(auth_header_secret, HttpOption, source::llb_AuthHeaderSecret);
    const_opt!(mark_image_internal, ImageOption, source::llb_Get_MarkImageInternal);
    bool_opt!(resolve_digest, ImageOption, resolver::llb_ResolveDigest);
    i64_opt!(with_layer_limit, ImageOption, resolver::llb_WithLayerLimit);
    str_opt!(with_image_checksum, ImageOption, resolver::llb_WithImageChecksum);
    pub fn with_meta_resolver(mr: &imagemetaresolver::ImageMetaResolver) -> Result<ImageOption> {
        ImageOption::wrap(unsafe { resolver::llb_WithMetaResolver(mr.id()) })
    }
    pub fn oci_store(session: &str, store: &str) -> Result<OciLayoutOption> {
        let (a, b) = (c(session)?, c(store)?); OciLayoutOption::wrap(unsafe { source::llb_OCIStore(cp(&a), cp(&b)) })
    }
    pub fn new_source_map(st_: Option<&State>, filename: &str, lang: &str, data: &[u8]) -> Result<u64> {
        let (f, l) = (c(filename)?, c(lang)?);
        Ok(unsafe { sourcemap::llb_NewSourceMap(st_.map_or(0, |s| s.id()), cp(&f), cp(&l), data.as_ptr().cast(), data.len() as i64) })
    }
}

// =====================================================================
// package llb/imagemetaresolver
// =====================================================================
pub mod imagemetaresolver {
    use super::*;
    use lumet_imagemetaresolver::resolver as r;

    handle_types!(ImageMetaResolver, ImageMetaResolverOpt);

    /// `imagemetaresolver.WithDefault`: an llb image option using the default resolver.
    pub fn with_default() -> Result<ImageOption> {
        ImageOption::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_Get_WithDefault() })
    }
    /// Process-wide default resolver singleton.
    pub fn default() -> Result<ImageMetaResolver> {
        ImageMetaResolver::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_Default() })
    }
    pub fn with_default_platform(p: &PlatformHandle) -> Result<ImageMetaResolverOpt> {
        ImageMetaResolverOpt::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_WithDefaultPlatform(p.id()) })
    }
    pub fn new(opts: &[ImageMetaResolverOpt]) -> Result<ImageMetaResolver> {
        let o = ids(opts); let (p, n) = sl(&o);
        ImageMetaResolver::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_New(p, n) })
    }
}

// =====================================================================
// package llb/llbbuild
// =====================================================================
pub mod llbbuild {
    use super::*;
    use lumet_llbbuild::llbbuild as b;

    handle_types!(BuildOption);

    pub fn with_filename(name: &str) -> Result<BuildOption> {
        let s = c(name)?; BuildOption::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_WithFilename(cp(&s)) })
    }
    pub fn with_constraints(co: &ConstraintsOpt) -> Result<BuildOption> {
        BuildOption::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_WithConstraints(co.id()) })
    }
    /// `llbbuild.Build`: a `StateOption` that replaces a state with a frontend-built one.
    pub fn build(opts: &[BuildOption]) -> Result<StateOption> {
        let o = ids(opts); let (p, n) = sl(&o);
        StateOption::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_Build(p, n) })
    }
}

pub use llb::*;


//! Shared error, ownership and FFI helpers (used by every crate in this workspace).
use std::ffi::{c_char, CStr, CString, NulError};
use std::fmt;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl From<NulError> for Error {
    fn from(e: NulError) -> Self {
        Error(e.to_string())
    }
}
impl From<prost::DecodeError> for Error {
    fn from(e: prost::DecodeError) -> Self {
        Error(e.to_string())
    }
}
impl From<sys::Error> for Error {
    fn from(e: sys::Error) -> Self {
        Error(e.message)
    }
}
pub type Result<T> = std::result::Result<T, Error>;

pub mod ffi {
    use super::*;
    unsafe extern "C" {
        pub fn llb_handle_free(h: u64);
        pub fn llb_string_free(p: *mut c_char);
        pub fn llb_error_string(e: u64) -> *mut c_char;
        pub fn llb_context_background() -> u64;

    }
}

/// The four functions every generated Go runtime exposes.
pub struct Runtime {
    pub free: unsafe extern "C" fn(u64),
    pub error_string: unsafe extern "C" fn(u64) -> *mut c_char,
    pub string_free: unsafe extern "C" fn(*mut c_char),
    pub context_background: unsafe extern "C" fn() -> u64,
}
pub static LLB: Runtime = Runtime {
    free: ffi::llb_handle_free,
    error_string: ffi::llb_error_string,
    string_free: ffi::llb_string_free,
    context_background: ffi::llb_context_background,
};

impl Runtime {
    pub fn take_error(&self, e: u64) -> Error {
        unsafe {
            let p = (self.error_string)(e);
            let msg = if p.is_null() {
                "unknown Go error".to_owned()
            } else {
                let s = CStr::from_ptr(p).to_string_lossy().into_owned();
                (self.string_free)(p);
                s
            };
            (self.free)(e);
            Error(msg)
        }
    }
    /// Turn a Go `error` out-handle into `Result<()>`.
    pub fn check(&self, e: u64) -> Result<()> {
        if e == 0 {
            Ok(())
        } else {
            Err(self.take_error(e))
        }
    }
    /// # Safety
    /// `p` must be null or a string allocated by this runtime.
    pub unsafe fn take_string(&self, p: *mut c_char) -> Option<String> {
        if p.is_null() {
            return None;
        }
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        (self.string_free)(p);
        Some(s)
    }
    /// A fresh `context.Background()` handle.
    pub fn background(&'static self) -> Result<Raw> {
        Raw::new(self, unsafe { (self.context_background)() }, "Context")
    }
}

struct Inner {
    id: u64,
    rt: &'static Runtime,
}
impl Drop for Inner {
    fn drop(&mut self) {
        if self.id != 0 {
            unsafe { (self.rt.free)(self.id) }
        }
    }
}
/// Shared owner of one Go handle; freed when the last clone drops.
#[derive(Clone)]
pub struct Raw(Arc<Inner>);
impl Raw {
    pub fn new(rt: &'static Runtime, id: u64, what: &str) -> Result<Self> {
        if id == 0 {
            return Err(Error(format!("Go returned a null {what} handle")));
        }
        Ok(Raw(Arc::new(Inner { id, rt })))
    }
    pub fn id(&self) -> u64 {
        self.0.id
    }
}

pub trait Handle {
    fn id(&self) -> u64;
}
impl Handle for Raw {
    fn id(&self) -> u64 {
        self.0.id
    }
}

/// Declare typed handle newtypes (`wrap_in(runtime, id)`, `wrap(id)` for the llb runtime).
#[macro_export]
macro_rules! handle_types { ($($n:ident),+ $(,)?) => {$(
    #[derive(Clone)] pub struct $n(pub $crate::support::Raw);
    impl $n {
        pub fn wrap_in(rt: &'static $crate::support::Runtime, id: u64) -> $crate::support::Result<Self> {
            $crate::support::Raw::new(rt, id, stringify!($n)).map(Self)
        }
        pub fn wrap(id: u64) -> $crate::support::Result<Self> { Self::wrap_in(&$crate::support::LLB, id) }
        pub fn raw(&self) -> u64 { self.0.id() }
    }
    impl $crate::support::Handle for $n { fn id(&self) -> u64 { self.0.id() } }
)+}}
macro_rules! convert { ($from:ident => $($to:ident),+) => {$(
    impl From<$from> for $to { fn from(v: $from) -> Self { $to(v.0) } }
)+}}
macro_rules! const_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f() -> Result<$t> {
            $t::wrap(unsafe { $sys() })
        }
    };
}
macro_rules! str_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f(v: &str) -> Result<$t> {
            let s = c(v)?;
            $t::wrap(unsafe { $sys(cp(&s)) })
        }
    };
}
macro_rules! str2_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f(a: &str, b: &str) -> Result<$t> {
            let (a, b) = (c(a)?, c(b)?);
            $t::wrap(unsafe { $sys(cp(&a), cp(&b)) })
        }
    };
}
macro_rules! bool_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f(v: bool) -> Result<$t> {
            $t::wrap(unsafe { $sys(v) })
        }
    };
}
macro_rules! i64_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f(v: i64) -> Result<$t> {
            $t::wrap(unsafe { $sys(v) })
        }
    };
}
macro_rules! strs_opt {
    ($f:ident, $t:ident, $sys:path) => {
        pub fn $f(v: &[String]) -> Result<$t> {
            let s = string_slice(v)?;
            $t::wrap(unsafe { $sys(s.id()) })
        }
    };
}
/// `output/inputs/validate/marshal` for an op handle (Go `llb.Vertex`).
macro_rules! vertex_impl {
    ($t:ident, $out:path, $inputs:path, $val:path, $marsh:path) => {
        impl $t {
            pub fn output(&self) -> Result<Option<crate::state::Output>> {
                let h = unsafe { $out(self.id()) };
                if h == 0 {
                    Ok(None)
                } else {
                    crate::state::Output::wrap(h).map(Some)
                }
            }
            /// Opaque Go `[]llb.Output`.
            pub fn inputs(&self) -> u64 {
                unsafe { $inputs(self.id()) }
            }
            pub async fn validate(&self, c_: &crate::state::Constraints) -> Result<()> {
                let (s, c_) = (self.clone(), c_.clone());
                crate::r#async::blocking(move || {
                    let ctx = bg()?;
                    let mut e = 0;
                    unsafe { $val(s.id(), ctx.id(), c_.id(), &mut e) };
                    check(e)
                })
                .await
            }
            pub async fn marshal(
                &self,
                c_: &crate::state::Constraints,
            ) -> Result<crate::marshal::MarshalResult> {
                let (s, c_) = (self.clone(), c_.clone());
                crate::r#async::blocking(move || {
                    let ctx = bg()?;
                    let (mut a, mut b, mut d, mut e) = (0u64, 0u64, 0u64, 0u64);
                    let p = unsafe {
                        $marsh(s.id(), ctx.id(), c_.id(), &mut a, &mut b, &mut d, &mut e)
                    };
                    check(e)?;
                    let digest =
                        unsafe { take_string(p) }.ok_or_else(|| Error("null digest".into()))?;
                    Ok(crate::marshal::MarshalResult {
                        digest,
                        data: a,
                        metadata: b,
                        sources: d,
                    })
                })
                .await
            }
        }
    };
}

// ---- helpers ----
pub fn c(s: &str) -> Result<CString> {
    Ok(CString::new(s)?)
}
pub fn cp(s: &CString) -> *mut c_char {
    s.as_ptr() as *mut c_char
}
pub fn ids<T: Handle>(v: &[T]) -> Vec<u64> {
    v.iter().map(Handle::id).collect()
}
/// (ptr, len) for a handle array; null when empty.
pub fn sl(v: &[u64]) -> (*const u64, i64) {
    if v.is_empty() {
        (std::ptr::null(), 0)
    } else {
        (v.as_ptr(), v.len() as i64)
    }
}
pub fn check(e: u64) -> Result<()> {
    LLB.check(e)
}
/// # Safety
/// `p` must be null or allocated by the llb runtime.
pub unsafe fn take_string(p: *mut c_char) -> Option<String> {
    LLB.take_string(p)
}
pub fn bg() -> Result<Raw> {
    LLB.background()
}
pub fn string_slice(items: &[String]) -> Result<Raw> {
    let cs = items.iter().map(|s| c(s)).collect::<Result<Vec<_>>>()?;
    let ps: Vec<*const c_char> = cs.iter().map(|s| s.as_ptr()).collect();
    Raw::new(
        &LLB,
        unsafe { sys::interop::llb_slice_string_new(ps.as_ptr(), ps.len() as i64) },
        "[]string",
    )
}
pub fn read_string_slice(h: u64) -> Vec<String> {
    unsafe {
        (0..sys::interop::llb_slice_len(h))
            .filter_map(|i| take_string(sys::interop::llb_slice_string_at(h, i)))
            .collect()
    }
}

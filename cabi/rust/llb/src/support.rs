//! Shared handwritten safety and ownership helpers for generated bindings.
use std::ffi::{c_char, c_void, CStr, CString, NulError};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AbiError {
    pub message: String,
}
impl AbiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for AbiError {}
pub type Result<T> = std::result::Result<T, AbiError>;

/// Convert a C ABI handle into a useful Rust error.  The Go runtime uses zero
/// for a missing result and stores errors in the same handle table.
pub fn check_handle(raw: u64, what: &'static str) -> Result<crate::Handle> {
    if raw == 0 {
        Err(AbiError::new(format!("{what} returned a null handle")))
    } else {
        Ok(crate::Handle(raw))
    }
}

pub fn error_from_handle(raw: u64) -> AbiError {
    if raw == 0 {
        return AbiError::new("unknown Go error");
    }
    unsafe {
        let p = crate::api::abi_error_string(raw);
        let message = if p.is_null() {
            "unknown Go error".to_owned()
        } else {
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            crate::api::abi_string_free(p);
            s
        };
        crate::api::abi_handle_free(raw);
        AbiError::new(message)
    }
}

pub fn result_handle(raw: u64, error: u64, what: &'static str) -> Result<crate::Handle> {
    if error != 0 {
        Err(error_from_handle(error))
    } else {
        check_handle(raw, what)
    }
}

pub fn cstring_arg(value: &str) -> Result<CString> {
    CString::new(value).map_err(|e| AbiError::new(format!("string contains NUL: {e}")))
}

pub fn handles(values: &[crate::Handle]) -> (*const u64, i64) {
    (values.as_ptr().cast::<u64>(), values.len() as i64)
}

pub fn bytes(value: &[u8]) -> (*const c_void, i64) {
    (value.as_ptr().cast(), value.len() as i64)
}

pub struct AbiString {
    ptr: *mut c_char,
    free: unsafe extern "C" fn(*mut c_char),
}
impl AbiString {
    pub unsafe fn from_raw(
        ptr: *mut c_char,
        free: unsafe extern "C" fn(*mut c_char),
    ) -> Option<Self> {
        (!ptr.is_null()).then_some(Self { ptr, free })
    }
    pub fn to_string_lossy(&self) -> String {
        unsafe { CStr::from_ptr(self.ptr).to_string_lossy().into_owned() }
    }
}
impl Drop for AbiString {
    fn drop(&mut self) {
        unsafe { (self.free)(self.ptr) }
    }
}
pub fn cstring(value: &str) -> std::result::Result<CString, NulError> {
    CString::new(value)
}
pub fn bytes_args(value: &[u8]) -> (*const std::ffi::c_void, i64) {
    (value.as_ptr().cast(), value.len() as i64)
}

//! Shared handwritten safety and ownership helpers for generated bindings.
use std::ffi::{c_char, CStr, CString, NulError};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AbiError { pub message: String }
impl AbiError { pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } } }
impl fmt::Display for AbiError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) } }
impl std::error::Error for AbiError {}
pub type Result<T> = std::result::Result<T, AbiError>;

pub struct AbiString { ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char) }
impl AbiString {
    pub unsafe fn from_raw(ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char)) -> Option<Self> { (!ptr.is_null()).then_some(Self { ptr, free }) }
    pub fn to_string_lossy(&self) -> String { unsafe { CStr::from_ptr(self.ptr).to_string_lossy().into_owned() } }
}
impl Drop for AbiString { fn drop(&mut self) { unsafe { (self.free)(self.ptr) } } }
pub fn cstring(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }
pub fn bytes_args(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }

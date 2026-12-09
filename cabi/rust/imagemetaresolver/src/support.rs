//! Shared handwritten safety and ownership helpers for generated bindings.
use std::ffi::{c_char, CStr, CString, NulError};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error { pub message: String }
impl Error { pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } } }
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) } }
impl std::error::Error for Error {}
impl From<NulError> for Error { fn from(error: NulError) -> Self { Self::new(error.to_string()) } }
pub type Result<T> = std::result::Result<T, Error>;

unsafe extern "C" {
    fn llb_imagemetaresolver_handle_free(handle: u64);
    fn llb_imagemetaresolver_string_free(value: *mut c_char);
    fn llb_imagemetaresolver_error_string(error: u64) -> *mut c_char;
}
pub fn error_from_handle(raw: u64) -> Error {
    if raw == 0 { return Error::new("unknown Go error"); }
    unsafe {
        let ptr = llb_imagemetaresolver_error_string(raw);
        let text = if ptr.is_null() { "unknown Go error".to_owned() } else {
            let value = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            llb_imagemetaresolver_string_free(ptr);
            value
        };
        llb_imagemetaresolver_handle_free(raw);
        Error::new(text)
    }
}
pub fn result_handle(raw: u64, error: u64, what: &'static str) -> Result<crate::Handle> {
    if error != 0 { return Err(error_from_handle(error)); }
    if raw == 0 { return Err(Error::new(format!("Go returned a null {what} handle"))); }
    Ok(crate::Handle(raw))
}
pub fn result_value<T>(value: T, error: u64) -> Result<T> {
    if error != 0 { Err(error_from_handle(error)) } else { Ok(value) }
}
pub fn handles(values: &[crate::Handle]) -> (*const u64, i64) { if values.is_empty() { (std::ptr::null(), 0) } else { (values.as_ptr().cast(), values.len() as i64) } }
pub fn bytes(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }
pub fn cstring_arg(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }

pub struct AbiString { ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char) }
impl AbiString {
    pub unsafe fn from_raw(ptr: *mut c_char, free: unsafe extern "C" fn(*mut c_char)) -> Option<Self> { (!ptr.is_null()).then_some(Self { ptr, free }) }
    pub fn to_string_lossy(&self) -> String { unsafe { CStr::from_ptr(self.ptr).to_string_lossy().into_owned() } }
}
impl Drop for AbiString { fn drop(&mut self) { unsafe { (self.free)(self.ptr) } } }
pub fn cstring(value: &str) -> std::result::Result<CString, NulError> { CString::new(value) }
pub fn bytes_args(value: &[u8]) -> (*const std::ffi::c_void, i64) { (value.as_ptr().cast(), value.len() as i64) }

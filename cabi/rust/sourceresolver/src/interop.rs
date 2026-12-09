//! Rust declarations for generated sourceresolver byte interop.
use std::ffi::c_void;

unsafe extern "C" {
    pub fn llb_sourceresolver_bytes_data(handle: u64, out_len: *mut i64) -> *const c_void;
}

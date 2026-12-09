//! Rust declarations for generated llb interop helpers.
use std::ffi::c_void;

unsafe extern "C" {
    pub fn llb_Definition_Bytes(def: u64, out_len: *mut i64, out_err: *mut u64) -> *mut c_void;
    pub fn llb_slice_string_new(items: *const *const std::ffi::c_char, len: i64) -> u64;
    pub fn llb_slice_state_new(items: *const u64, len: i64, out_err: *mut u64) -> u64;
    pub fn llb_PassthroughInputs_New(states: *const u64, outputs: *const bool, len: i64, out_err: *mut u64) -> u64;
    pub fn llb_slice_len(handle: u64) -> i64;
    pub fn llb_slice_string_at(handle: u64, index: i64) -> *mut std::ffi::c_char;
}

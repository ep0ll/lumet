//! Rust API for buildkit `client/llb/llbbuild`.
use std::ffi::c_char;

pub mod llbbuild;
pub use llbbuild::*;

unsafe extern "C" {
    fn llb_llbbuild_handle_free(h: u64);
    fn llb_llbbuild_string_free(p: *mut c_char);
    fn llb_llbbuild_error_string(e: u64) -> *mut c_char;
    fn llb_llbbuild_context_background() -> u64;
}
pub static LLBBUILD: llb::Runtime = llb::Runtime {
    free: llb_llbbuild_handle_free,
    error_string: llb_llbbuild_error_string,
    string_free: llb_llbbuild_string_free,
    context_background: llb_llbbuild_context_background,
};

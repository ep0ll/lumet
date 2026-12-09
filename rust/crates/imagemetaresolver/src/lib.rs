//! Rust API for buildkit `client/llb/imagemetaresolver`.
use std::ffi::c_char;

pub mod resolver;
pub use resolver::*;

unsafe extern "C" {
    fn llb_imagemetaresolver_handle_free(h: u64);
    fn llb_imagemetaresolver_string_free(p: *mut c_char);
    fn llb_imagemetaresolver_error_string(e: u64) -> *mut c_char;
    fn llb_imagemetaresolver_context_background() -> u64;
}
/// Go runtime of this package (owns the handles it returns).
pub static IMR: llb::Runtime = llb::Runtime {
    free: llb_imagemetaresolver_handle_free,
    error_string: llb_imagemetaresolver_error_string,
    string_free: llb_imagemetaresolver_string_free,
    context_background: llb_imagemetaresolver_context_background,
};

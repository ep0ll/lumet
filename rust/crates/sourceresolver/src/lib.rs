//! Rust API for buildkit `client/llb/sourceresolver`.
use std::ffi::c_char;

pub mod imageresolver;
pub mod types;
pub use imageresolver::*;
pub use types::*;

unsafe extern "C" {
    fn llb_sourceresolver_handle_free(h: u64);
    fn llb_sourceresolver_string_free(p: *mut c_char);
    fn llb_sourceresolver_error_string(e: u64) -> *mut c_char;
    fn llb_sourceresolver_context_background() -> u64;
}
pub static SR: llb::Runtime = llb::Runtime {
    free: llb_sourceresolver_handle_free,
    error_string: llb_sourceresolver_error_string,
    string_free: llb_sourceresolver_string_free,
    context_background: llb_sourceresolver_context_background,
};

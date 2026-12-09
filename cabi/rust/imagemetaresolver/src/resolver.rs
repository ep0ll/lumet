//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_imagemetaresolver_Get_WithDefault() -> u64;
    pub fn llb_imagemetaresolver_Default() -> u64;
    pub fn llb_imagemetaresolver_New(with: *const u64, withLen: i64) -> u64;
    pub fn llb_imagemetaresolver_WithDefaultPlatform(p: u64) -> u64;
}

/// Rust façade for `llb_imagemetaresolver_Get_WithDefault`.
pub fn imagemetaresolver_get_with_default() -> u64 { unsafe { llb_imagemetaresolver_Get_WithDefault() } }

/// Rust façade for `llb_imagemetaresolver_Default`.
pub fn imagemetaresolver_default() -> u64 { unsafe { llb_imagemetaresolver_Default() } }

/// Rust façade for `llb_imagemetaresolver_New`.
pub fn imagemetaresolver_new(with: *const u64, withLen: i64) -> u64 { unsafe { llb_imagemetaresolver_New(with, withLen) } }

/// Rust façade for `llb_imagemetaresolver_WithDefaultPlatform`.
pub fn imagemetaresolver_with_default_platform(p: u64) -> u64 { unsafe { llb_imagemetaresolver_WithDefaultPlatform(p) } }

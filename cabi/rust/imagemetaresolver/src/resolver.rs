//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_imagemetaresolver_Get_WithDefault() -> u64;
    pub fn llb_imagemetaresolver_Default() -> u64;
    pub fn llb_imagemetaresolver_New(with: *const u64, withLen: i64) -> u64;
    pub fn llb_imagemetaresolver_WithDefaultPlatform(p: u64) -> u64;
}

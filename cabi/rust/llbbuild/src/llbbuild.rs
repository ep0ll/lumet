//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_llbbuild_Build(opt: *const u64, optLen: i64) -> u64;
    pub fn llb_llbbuild_NewBuildOp(source: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_llbbuild_WithConstraints(co: u64) -> u64;
    pub fn llb_llbbuild_WithFilename(r#fn: *mut c_char) -> u64;
}

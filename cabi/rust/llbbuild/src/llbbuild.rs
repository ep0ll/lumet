//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_llbbuild_Build(opt: *const u64, optLen: i64) -> u64;
    pub fn llb_llbbuild_NewBuildOp(source: u64, opt: *const u64, optLen: i64) -> u64;
    pub fn llb_llbbuild_WithConstraints(co: u64) -> u64;
    pub fn llb_llbbuild_WithFilename(r#fn: *mut c_char) -> u64;
}

/// Rust façade for `llb_llbbuild_Build`.
pub fn llbbuild_build(opt: *const u64, optLen: i64) -> u64 { unsafe { llb_llbbuild_Build(opt, optLen) } }

/// Rust façade for `llb_llbbuild_NewBuildOp`.
pub fn llbbuild_new_build_op(source: u64, opt: *const u64, optLen: i64) -> u64 { unsafe { llb_llbbuild_NewBuildOp(source, opt, optLen) } }

/// Rust façade for `llb_llbbuild_WithConstraints`.
pub fn llbbuild_with_constraints(co: u64) -> u64 { unsafe { llb_llbbuild_WithConstraints(co) } }

/// Rust façade for `llb_llbbuild_WithFilename`.
pub fn llbbuild_with_filename(r#fn: *mut c_char) -> u64 { unsafe { llb_llbbuild_WithFilename(r#fn) } }

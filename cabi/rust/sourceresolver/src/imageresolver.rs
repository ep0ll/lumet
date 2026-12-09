//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_sourceresolver_ImageMetaResolver_ResolveImageConfig(self_: u64, ctx: u64, r#ref: *mut c_char, opt: u64, out1: *mut *mut c_char, out2: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_sourceresolver_NewImageMetaResolver(mr: u64) -> u64;
}

//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_ResolveDigest(v: bool) -> u64;
    pub fn llb_WithImageChecksum(dgst: *mut c_char) -> u64;
    pub fn llb_WithLayerLimit(l: i64) -> u64;
    pub fn llb_WithMetaResolver(mr: u64) -> u64;
}

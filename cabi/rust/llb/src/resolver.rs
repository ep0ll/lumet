//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_ResolveDigest(v: bool) -> u64;
    pub fn llb_WithImageChecksum(dgst: *mut c_char) -> u64;
    pub fn llb_WithLayerLimit(l: i64) -> u64;
    pub fn llb_WithMetaResolver(mr: u64) -> u64;
}

/// Rust façade for `llb_ResolveDigest`.
pub fn resolve_digest(v: bool) -> u64 { unsafe { llb_ResolveDigest(v) } }

/// Rust façade for `llb_WithImageChecksum`.
pub fn with_image_checksum(dgst: *mut c_char) -> u64 { unsafe { llb_WithImageChecksum(dgst) } }

/// Rust façade for `llb_WithLayerLimit`.
pub fn with_layer_limit(l: i64) -> u64 { unsafe { llb_WithLayerLimit(l) } }

/// Rust façade for `llb_WithMetaResolver`.
pub fn with_meta_resolver(mr: u64) -> u64 { unsafe { llb_WithMetaResolver(mr) } }

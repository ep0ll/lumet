//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_sourceresolver_ImageMetaResolver_ResolveImageConfig(self_: u64, ctx: u64, r#ref: *mut c_char, opt: u64, out1: *mut *mut c_char, out2: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_sourceresolver_NewImageMetaResolver(mr: u64) -> u64;
}

/// Rust façade for `llb_sourceresolver_ImageMetaResolver_ResolveImageConfig`.
pub fn sourceresolver_image_meta_resolver_resolve_image_config(self_: u64, ctx: u64, r#ref: *mut c_char, opt: u64, out1: *mut *mut c_char, out2: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_sourceresolver_ImageMetaResolver_ResolveImageConfig(self_, ctx, r#ref, opt, out1, out2, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_sourceresolver_NewImageMetaResolver`.
pub fn sourceresolver_new_image_meta_resolver(mr: u64) -> u64 { unsafe { llb_sourceresolver_NewImageMetaResolver(mr) } }

//! imageresolver.go: `ImageMetaResolver` on top of a `MetaResolver`.
use std::ptr;

use llb::r#async::blocking;
use llb::support::{c, cp, Error, Result};
use llb::{handle_types, Handle};
use sys::imageresolver as i;

use crate::types::{MetaResolver, Opt};
use crate::SR;
use sys::interop::llb_sourceresolver_bytes_data;

handle_types!(ImageMetaResolver, ConfigBytes);

/// Result of `ResolveImageConfig`.
pub struct ImageConfig { pub reference: String, pub digest: String, pub config: ConfigBytes }

impl ConfigBytes {
    /// Copy the image config JSON out of the Go runtime.
    pub fn to_vec(&self) -> Vec<u8> {
        let mut len = 0i64;
        let p = unsafe { llb_sourceresolver_bytes_data(self.id(), &mut len) };
        if p.is_null() {
            Vec::new()
        } else {
            let value = unsafe { std::slice::from_raw_parts(p as *const u8, len as usize).to_vec() };
            unsafe { (SR.string_free)(p as *mut std::ffi::c_char) };
            value
        }
    }
}

impl ImageMetaResolver {
    pub fn new(mr: &MetaResolver) -> Result<Self> {
        Self::wrap_in(&SR, unsafe { i::llb_sourceresolver_NewImageMetaResolver(mr.id()) })
    }
    pub async fn resolve_image_config(&self, reference: &str, opt: &Opt) -> Result<ImageConfig> {
        resolve_image_config(self, reference, opt).await
    }
}

/// Resolve with any `llb.ImageMetaResolver` handle (e.g. one from the `imagemetaresolver` crate).
pub async fn resolve_image_config<R>(resolver: &R, reference: &str, opt: &Opt) -> Result<ImageConfig>
where R: Handle + Clone + Send + 'static {
    let (r, opt, reference) = (resolver.clone(), opt.clone(), c(reference)?);
    blocking(move || {
        let ctx = SR.background()?;
        let (mut digest, mut config, mut e) = (ptr::null_mut(), 0u64, 0u64);
        let rf = unsafe {
            i::llb_sourceresolver_ImageMetaResolver_ResolveImageConfig(
                r.id(), ctx.id(), cp(&reference), opt.id(), &mut digest, &mut config, &mut e)
        };
        if e != 0 {
            unsafe {
                let _ = SR.take_string(digest);
                if config != 0 { (SR.free)(config) }
            }
            return Err(SR.take_error(e));
        }
        let reference = unsafe { SR.take_string(rf) }.ok_or_else(|| Error("null resolved ref".into()))?;
        let digest = unsafe { SR.take_string(digest) }.ok_or_else(|| Error("null digest".into()))?;
        Ok(ImageConfig { reference, digest, config: ConfigBytes::wrap_in(&SR, config)? })
    }).await
}

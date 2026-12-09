//! resolver.go: the default registry-backed `ImageMetaResolver`.
use llb::support::{ids, sl, Result};
use llb::{handle_types, Handle, ImageOption, PlatformHandle};
use sys::resolver as r;

use crate::IMR;

handle_types!(ImageMetaResolver, ImageMetaResolverOpt);

/// `imagemetaresolver.WithDefault`: llb image option using the default resolver.
pub fn with_default() -> Result<ImageOption> {
    ImageOption::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_Get_WithDefault() })
}
/// Process-wide default resolver.
pub fn default() -> Result<ImageMetaResolver> {
    ImageMetaResolver::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_Default() })
}
pub fn with_default_platform(p: &PlatformHandle) -> Result<ImageMetaResolverOpt> {
    ImageMetaResolverOpt::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_WithDefaultPlatform(p.id()) })
}
pub fn new(opts: &[ImageMetaResolverOpt]) -> Result<ImageMetaResolver> {
    let o = ids(opts); let (p, n) = sl(&o);
    ImageMetaResolver::wrap_in(&IMR, unsafe { r::llb_imagemetaresolver_New(p, n) })
}

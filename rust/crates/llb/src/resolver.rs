//! resolver.go: image-resolution options (`llb.WithMetaResolver`, ...).
use sys::resolver as r;

use crate::source::ImageOption;
use crate::support::*;

/// `mr` is any `llb.ImageMetaResolver` handle (see the `imagemetaresolver` crate).
pub fn with_meta_resolver(mr: &impl Handle) -> Result<ImageOption> {
    ImageOption::wrap(unsafe { r::llb_WithMetaResolver(mr.id()) })
}
bool_opt!(resolve_digest, ImageOption, r::llb_ResolveDigest);
i64_opt!(with_layer_limit, ImageOption, r::llb_WithLayerLimit);
str_opt!(with_image_checksum, ImageOption, r::llb_WithImageChecksum);

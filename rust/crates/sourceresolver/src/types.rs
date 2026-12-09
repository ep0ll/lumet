//! types.go: `MetaResolver`, resolver kinds and checksum algorithms.
use llb::r#async::blocking;
use llb::support::Result;
use llb::{handle_types, Handle};
use sys::types as t;

use crate::SR;

// `Opt`, `SourceOp` and `MetaResponse` are Go structs passed by handle; no ABI constructors yet.
handle_types!(MetaResolver, Opt, SourceOp, MetaResponse);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolverType { Registry, OciLayout }
impl ResolverType {
    pub fn raw(self) -> i64 { unsafe { match self {
        ResolverType::Registry => t::llb_sourceresolver_Get_ResolverTypeRegistry(),
        ResolverType::OciLayout => t::llb_sourceresolver_Get_ResolverTypeOCILayout() } } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolveHttpChecksumAlgo { Sha256, Sha384, Sha512 }
impl ResolveHttpChecksumAlgo {
    pub fn raw(self) -> i64 { unsafe { match self {
        Self::Sha256 => t::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA256(),
        Self::Sha384 => t::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA384(),
        Self::Sha512 => t::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA512() } } }
}

impl MetaResolver {
    pub async fn resolve_source_metadata(&self, op: &SourceOp, opt: &Opt) -> Result<MetaResponse> {
        let (me, op, opt) = (self.clone(), op.clone(), opt.clone());
        blocking(move || {
            let ctx = SR.background()?; let mut e = 0;
            let h = unsafe {
                t::llb_sourceresolver_MetaResolver_ResolveSourceMetadata(me.id(), ctx.id(), op.id(), opt.id(), &mut e)
            };
            SR.check(e)?;
            MetaResponse::wrap_in(&SR, h)
        }).await
    }
}

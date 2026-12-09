//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA256() -> i64;
    pub fn llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA384() -> i64;
    pub fn llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA512() -> i64;
    pub fn llb_sourceresolver_Get_ResolverTypeOCILayout() -> i64;
    pub fn llb_sourceresolver_Get_ResolverTypeRegistry() -> i64;
    pub fn llb_sourceresolver_MetaResolver_ResolveSourceMetadata(self_: u64, ctx: u64, op: u64, opt: u64, outErr: *mut u64) -> u64;
}

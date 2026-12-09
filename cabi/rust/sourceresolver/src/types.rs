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

/// Rust façade for `llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA256`.
pub fn sourceresolver_get_resolve_h_t_t_p_checksum_algo_s_h_a256() -> i64 { unsafe { llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA256() } }

/// Rust façade for `llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA384`.
pub fn sourceresolver_get_resolve_h_t_t_p_checksum_algo_s_h_a384() -> i64 { unsafe { llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA384() } }

/// Rust façade for `llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA512`.
pub fn sourceresolver_get_resolve_h_t_t_p_checksum_algo_s_h_a512() -> i64 { unsafe { llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA512() } }

/// Rust façade for `llb_sourceresolver_Get_ResolverTypeOCILayout`.
pub fn sourceresolver_get_resolver_type_o_c_i_layout() -> i64 { unsafe { llb_sourceresolver_Get_ResolverTypeOCILayout() } }

/// Rust façade for `llb_sourceresolver_Get_ResolverTypeRegistry`.
pub fn sourceresolver_get_resolver_type_registry() -> i64 { unsafe { llb_sourceresolver_Get_ResolverTypeRegistry() } }

/// Rust façade for `llb_sourceresolver_MetaResolver_ResolveSourceMetadata`.
pub fn sourceresolver_meta_resolver_resolve_source_metadata(self_: u64, ctx: u64, op: u64, opt: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_sourceresolver_MetaResolver_ResolveSourceMetadata(self_, ctx, op, opt, &mut error) }; crate::support::result_value(value, error) }

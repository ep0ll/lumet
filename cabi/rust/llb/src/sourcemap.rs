//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_NewSourceMap(st: u64, filename: *mut c_char, lang: *mut c_char, dt: *const c_void, dtLen: i64) -> u64;
    pub fn llb_SourceMap_Location(self_: u64, r: u64) -> u64;
    pub fn llb_NewSourceMapRanges(
        data: *const c_void,
        data_len: i64,
        out_err: *mut u64,
    ) -> u64;
}

/// Rust façade for `llb_NewSourceMap`.
pub fn new_source_map(st: u64, filename: *mut c_char, lang: *mut c_char, dt: *const c_void, dtLen: i64) -> u64 { unsafe { llb_NewSourceMap(st, filename, lang, dt, dtLen) } }

/// Rust façade for `llb_SourceMap_Location`.
pub fn source_map_location(self_: u64, r: u64) -> u64 { unsafe { llb_SourceMap_Location(self_, r) } }

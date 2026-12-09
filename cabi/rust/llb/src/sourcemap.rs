//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_NewSourceMap(st: u64, filename: *mut c_char, lang: *mut c_char, dt: *const c_void, dtLen: i64) -> u64;
    pub fn llb_SourceMap_Location(self_: u64, r: u64) -> u64;
}

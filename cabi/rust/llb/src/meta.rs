//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_AddEnv(key: *mut c_char, value: *mut c_char) -> u64;
    pub fn llb_AddEnvf(key: *mut c_char, value: *mut c_char, v: *const u64, vLen: i64) -> u64;
    pub fn llb_DelEnv(key: *mut c_char) -> u64;
    pub fn llb_Dir(str: *mut c_char) -> u64;
    pub fn llb_Dirf(str: *mut c_char, v: *const u64, vLen: i64) -> u64;
    pub fn llb_EnvList_AddOrReplace(self_: u64, k: *mut c_char, v: *mut c_char) -> u64;
    pub fn llb_EnvList_Delete(self_: u64, k: *mut c_char) -> u64;
    pub fn llb_EnvList_Get(self_: u64, k: *mut c_char, out1: *mut bool) -> *mut c_char;
    pub fn llb_EnvList_Keys(self_: u64) -> u64;
    pub fn llb_EnvList_SetDefault(self_: u64, k: *mut c_char, v: *mut c_char) -> u64;
    pub fn llb_EnvList_ToArray(self_: u64) -> u64;
    pub fn llb_Hostname(str: *mut c_char) -> u64;
    pub fn llb_Network(v: i32) -> u64;
    pub fn llb_Reset(other: u64) -> u64;
    pub fn llb_Security(v: i32) -> u64;
    pub fn llb_User(str: *mut c_char) -> u64;
}

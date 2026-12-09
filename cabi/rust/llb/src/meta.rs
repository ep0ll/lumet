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

/// Rust façade for `llb_AddEnv`.
pub fn add_env(key: *mut c_char, value: *mut c_char) -> u64 { unsafe { llb_AddEnv(key, value) } }

/// Rust façade for `llb_AddEnvf`.
pub fn add_envf(key: *mut c_char, value: *mut c_char, v: *const u64, vLen: i64) -> u64 { unsafe { llb_AddEnvf(key, value, v, vLen) } }

/// Rust façade for `llb_DelEnv`.
pub fn del_env(key: *mut c_char) -> u64 { unsafe { llb_DelEnv(key) } }

/// Rust façade for `llb_Dir`.
pub fn dir(str: *mut c_char) -> u64 { unsafe { llb_Dir(str) } }

/// Rust façade for `llb_Dirf`.
pub fn dirf(str: *mut c_char, v: *const u64, vLen: i64) -> u64 { unsafe { llb_Dirf(str, v, vLen) } }

/// Rust façade for `llb_EnvList_AddOrReplace`.
pub fn env_list_add_or_replace(self_: u64, k: *mut c_char, v: *mut c_char) -> u64 { unsafe { llb_EnvList_AddOrReplace(self_, k, v) } }

/// Rust façade for `llb_EnvList_Delete`.
pub fn env_list_delete(self_: u64, k: *mut c_char) -> u64 { unsafe { llb_EnvList_Delete(self_, k) } }

/// Rust façade for `llb_EnvList_Get`.
pub fn env_list_get(self_: u64, k: *mut c_char, out1: *mut bool) -> *mut c_char { unsafe { llb_EnvList_Get(self_, k, out1) } }

/// Rust façade for `llb_EnvList_Keys`.
pub fn env_list_keys(self_: u64) -> u64 { unsafe { llb_EnvList_Keys(self_) } }

/// Rust façade for `llb_EnvList_SetDefault`.
pub fn env_list_set_default(self_: u64, k: *mut c_char, v: *mut c_char) -> u64 { unsafe { llb_EnvList_SetDefault(self_, k, v) } }

/// Rust façade for `llb_EnvList_ToArray`.
pub fn env_list_to_array(self_: u64) -> u64 { unsafe { llb_EnvList_ToArray(self_) } }

/// Rust façade for `llb_Hostname`.
pub fn hostname(str: *mut c_char) -> u64 { unsafe { llb_Hostname(str) } }

/// Rust façade for `llb_Network`.
pub fn network(v: i32) -> u64 { unsafe { llb_Network(v) } }

/// Rust façade for `llb_Reset`.
pub fn reset(other: u64) -> u64 { unsafe { llb_Reset(other) } }

/// Rust façade for `llb_Security`.
pub fn security(v: i32) -> u64 { unsafe { llb_Security(v) } }

/// Rust façade for `llb_User`.
pub fn user(str: *mut c_char) -> u64 { unsafe { llb_User(str) } }

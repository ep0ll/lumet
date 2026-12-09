//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Definition_FromPB(self_: u64, x: u64) -> u64;
    pub fn llb_Definition_Head(self_: u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_Definition_ToPB(self_: u64) -> u64;
    pub fn llb_MarshalCacheInstance_Load(self_: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_MarshalCacheInstance_Release(self_: u64) -> u64;
    pub fn llb_MarshalCacheInstance_Store(self_: u64, dt: *const c_void, dtLen: i64, md: u64, srcs: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_MarshalCache_Acquire(self_: u64) -> u64;
    pub fn llb_MarshalConstraints(base: u64, r#override: u64, out1: *mut u64) -> u64;
    pub fn llb_ReadFrom(r: u64, outErr: *mut u64) -> u64;
    pub fn llb_WriteTo(def: u64, w: u64, outErr: *mut u64) -> u64;
}

/// Rust façade for `llb_Definition_FromPB`.
pub fn definition_from_p_b(self_: u64, x: u64) -> u64 { unsafe { llb_Definition_FromPB(self_, x) } }

/// Rust façade for `llb_Definition_Head`.
pub fn definition_head(self_: u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_Definition_Head(self_, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_Definition_ToPB`.
pub fn definition_to_p_b(self_: u64) -> u64 { unsafe { llb_Definition_ToPB(self_) } }

/// Rust façade for `llb_MarshalCacheInstance_Load`.
pub fn marshal_cache_instance_load(self_: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_MarshalCacheInstance_Load(self_, c, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_MarshalCacheInstance_Release`.
pub fn marshal_cache_instance_release(self_: u64) -> u64 { unsafe { llb_MarshalCacheInstance_Release(self_) } }

/// Rust façade for `llb_MarshalCacheInstance_Store`.
pub fn marshal_cache_instance_store(self_: u64, dt: *const c_void, dtLen: i64, md: u64, srcs: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_MarshalCacheInstance_Store(self_, dt, dtLen, md, srcs, c, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_MarshalCache_Acquire`.
pub fn marshal_cache_acquire(self_: u64) -> u64 { unsafe { llb_MarshalCache_Acquire(self_) } }

/// Rust façade for `llb_MarshalConstraints`.
pub fn marshal_constraints(base: u64, r#override: u64, out1: *mut u64) -> u64 { unsafe { llb_MarshalConstraints(base, r#override, out1) } }

/// Rust façade for `llb_ReadFrom`.
pub fn read_from(r: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_ReadFrom(r, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_WriteTo`.
pub fn write_to(def: u64, w: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_WriteTo(def, w, &mut error) }; crate::support::result_value(value, error) }

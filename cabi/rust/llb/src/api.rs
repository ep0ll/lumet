//! Handwritten ergonomic Rust façade over the generated `llb` ABI.

use prost::Message;
use solver::proto::pb;

use crate::{AbiError, Handle, Result};

unsafe extern "C" {
    fn llb_NewDefinitionOp_FromBytes(
        data: *const core::ffi::c_void,
        data_len: i64,
        out_err: *mut u64,
    ) -> u64;
    fn llb_error_string(error: u64) -> *mut core::ffi::c_char;
    fn llb_string_free(value: *mut core::ffi::c_char);
    fn llb_handle_free(handle: u64);
}

/// An owned Go `llb.DefinitionOp` stored in the C ABI runtime table.
#[repr(transparent)]
#[derive(Debug)]
pub struct DefinitionOp(pub Handle);

impl DefinitionOp {
    pub fn new(definition: &pb::Definition) -> Result<Self> {
        let bytes = definition.encode_to_vec();
        let mut err = 0;
        let handle = unsafe {
            llb_NewDefinitionOp_FromBytes(bytes.as_ptr().cast(), bytes.len() as i64, &mut err)
        };
        if err != 0 {
            let message = unsafe {
                let ptr = llb_error_string(err);
                let text = if ptr.is_null() { "unknown Go error".to_owned() } else {
                    let value = std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned();
                    llb_string_free(ptr);
                    value
                };
                llb_handle_free(err);
                text
            };
            return Err(AbiError::new(message));
        }
        if handle == 0 {
            return Err(AbiError::new("Go returned a null DefinitionOp handle"));
        }
        Ok(Self(Handle(handle)))
    }

    pub fn raw(&self) -> u64 { self.0.0 }
}

impl Drop for DefinitionOp {
    fn drop(&mut self) { unsafe { llb_handle_free(self.raw()) } }
}

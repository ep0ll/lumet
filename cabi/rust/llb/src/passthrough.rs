//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_NewPassthrough(id: *mut c_char, inputs: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_NewPassthroughOp(id: *mut c_char, inputs: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_PassthroughOp_Inputs(self_: u64) -> u64;
    pub fn llb_PassthroughOp_Marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_PassthroughOp_Output(self_: u64) -> u64;
    pub fn llb_PassthroughOp_OutputAt(self_: u64, index: i64) -> u64;
    pub fn llb_PassthroughOp_Validate(self_: u64, arg0: u64, arg1: u64, outErr: *mut u64) -> u64;
}

/// Rust façade for `llb_NewPassthrough`.
pub fn new_passthrough(id: *mut c_char, inputs: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_NewPassthrough(id, inputs, opts, optsLen) } }

/// Rust façade for `llb_NewPassthroughOp`.
pub fn new_passthrough_op(id: *mut c_char, inputs: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_NewPassthroughOp(id, inputs, opts, optsLen) } }

/// Rust façade for `llb_PassthroughOp_Inputs`.
pub fn passthrough_op_inputs(self_: u64) -> u64 { unsafe { llb_PassthroughOp_Inputs(self_) } }

/// Rust façade for `llb_PassthroughOp_Marshal`.
pub fn passthrough_op_marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_PassthroughOp_Marshal(self_, ctx, constraints, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_PassthroughOp_Output`.
pub fn passthrough_op_output(self_: u64) -> u64 { unsafe { llb_PassthroughOp_Output(self_) } }

/// Rust façade for `llb_PassthroughOp_OutputAt`.
pub fn passthrough_op_output_at(self_: u64, index: i64) -> u64 { unsafe { llb_PassthroughOp_OutputAt(self_, index) } }

/// Rust façade for `llb_PassthroughOp_Validate`.
pub fn passthrough_op_validate(self_: u64, arg0: u64, arg1: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_PassthroughOp_Validate(self_, arg0, arg1, &mut error) }; crate::support::result_value(value, error) }

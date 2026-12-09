//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Merge(inputs: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_MergeOp_Inputs(self_: u64) -> u64;
    pub fn llb_MergeOp_Marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_MergeOp_Output(self_: u64) -> u64;
    pub fn llb_MergeOp_Validate(self_: u64, ctx: u64, constraints: u64, outErr: *mut u64) -> u64;
    pub fn llb_NewMerge(inputs: u64, c: u64) -> u64;
}

/// Rust façade for `llb_Merge`.
pub fn merge(inputs: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Merge(inputs, opts, optsLen) } }

/// Rust façade for `llb_MergeOp_Inputs`.
pub fn merge_op_inputs(self_: u64) -> u64 { unsafe { llb_MergeOp_Inputs(self_) } }

/// Rust façade for `llb_MergeOp_Marshal`.
pub fn merge_op_marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_MergeOp_Marshal(self_, ctx, constraints, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_MergeOp_Output`.
pub fn merge_op_output(self_: u64) -> u64 { unsafe { llb_MergeOp_Output(self_) } }

/// Rust façade for `llb_MergeOp_Validate`.
pub fn merge_op_validate(self_: u64, ctx: u64, constraints: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_MergeOp_Validate(self_, ctx, constraints, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_NewMerge`.
pub fn new_merge(inputs: u64, c: u64) -> u64 { unsafe { llb_NewMerge(inputs, c) } }

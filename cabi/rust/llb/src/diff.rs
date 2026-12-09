//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_Diff(lower: u64, upper: u64, opts: *const u64, optsLen: i64) -> u64;
    pub fn llb_DiffOp_Inputs(self_: u64) -> u64;
    pub fn llb_DiffOp_Marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_DiffOp_Output(self_: u64) -> u64;
    pub fn llb_DiffOp_Validate(self_: u64, ctx: u64, constraints: u64, outErr: *mut u64) -> u64;
    pub fn llb_NewDiff(lower: u64, upper: u64, c: u64) -> u64;
}

/// Rust façade for `llb_Diff`.
pub fn diff(lower: u64, upper: u64, opts: *const u64, optsLen: i64) -> u64 { unsafe { llb_Diff(lower, upper, opts, optsLen) } }

/// Rust façade for `llb_DiffOp_Inputs`.
pub fn diff_op_inputs(self_: u64) -> u64 { unsafe { llb_DiffOp_Inputs(self_) } }

/// Rust façade for `llb_DiffOp_Marshal`.
pub fn diff_op_marshal(self_: u64, ctx: u64, constraints: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_DiffOp_Marshal(self_, ctx, constraints, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_DiffOp_Output`.
pub fn diff_op_output(self_: u64) -> u64 { unsafe { llb_DiffOp_Output(self_) } }

/// Rust façade for `llb_DiffOp_Validate`.
pub fn diff_op_validate(self_: u64, ctx: u64, constraints: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_DiffOp_Validate(self_, ctx, constraints, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_NewDiff`.
pub fn new_diff(lower: u64, upper: u64, c: u64) -> u64 { unsafe { llb_NewDiff(lower, upper, c) } }

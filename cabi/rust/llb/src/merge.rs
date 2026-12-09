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

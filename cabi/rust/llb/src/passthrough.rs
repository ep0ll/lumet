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

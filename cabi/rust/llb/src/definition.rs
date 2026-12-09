//! Generated ABI declarations for the corresponding Go source file.
use super::{c_char, c_void, Handle};

unsafe extern "C" {
    pub fn llb_DefinitionOp_Inputs(self_: u64) -> u64;
    pub fn llb_DefinitionOp_Marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64, outErr: *mut u64) -> *mut c_char;
    pub fn llb_DefinitionOp_Output(self_: u64) -> u64;
    pub fn llb_DefinitionOp_ToInput(self_: u64, ctx: u64, c: u64, outErr: *mut u64) -> u64;
    pub fn llb_DefinitionOp_Validate(self_: u64, arg0: u64, arg1: u64, outErr: *mut u64) -> u64;
    pub fn llb_DefinitionOp_Vertex(self_: u64, arg0: u64, arg1: u64) -> u64;
    pub fn llb_NewDefinitionOp(def: u64, outErr: *mut u64) -> u64;
}

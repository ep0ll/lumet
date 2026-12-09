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

/// Rust façade for `llb_DefinitionOp_Inputs`.
pub fn definition_op_inputs(self_: u64) -> u64 { unsafe { llb_DefinitionOp_Inputs(self_) } }

/// Rust façade for `llb_DefinitionOp_Marshal`.
pub fn definition_op_marshal(self_: u64, ctx: u64, c: u64, out1: *mut u64, out2: *mut u64, out3: *mut u64) -> crate::Result<*mut c_char> { let mut error = 0u64; let value = unsafe { llb_DefinitionOp_Marshal(self_, ctx, c, out1, out2, out3, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_DefinitionOp_Output`.
pub fn definition_op_output(self_: u64) -> u64 { unsafe { llb_DefinitionOp_Output(self_) } }

/// Rust façade for `llb_DefinitionOp_ToInput`.
pub fn definition_op_to_input(self_: u64, ctx: u64, c: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_DefinitionOp_ToInput(self_, ctx, c, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_DefinitionOp_Validate`.
pub fn definition_op_validate(self_: u64, arg0: u64, arg1: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_DefinitionOp_Validate(self_, arg0, arg1, &mut error) }; crate::support::result_value(value, error) }

/// Rust façade for `llb_DefinitionOp_Vertex`.
pub fn definition_op_vertex(self_: u64, arg0: u64, arg1: u64) -> u64 { unsafe { llb_DefinitionOp_Vertex(self_, arg0, arg1) } }

/// Rust façade for `llb_NewDefinitionOp`.
pub fn new_definition_op(def: u64) -> crate::Result<u64> { let mut error = 0u64; let value = unsafe { llb_NewDefinitionOp(def, &mut error) }; crate::support::result_value(value, error) }

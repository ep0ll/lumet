//! definition.go: `DefinitionOp`, an op backed by an existing `pb::Definition`.
use prost::Message;
use solver::proto::pb;
use sys::definition as d;

use crate::support::*;

handle_types!(DefinitionOp);

impl DefinitionOp {
    pub fn new(def: &pb::Definition) -> Result<Self> {
        let b = def.encode_to_vec();
        let mut err = 0;
        let h = unsafe {
            sys::api::llb_NewDefinitionOp_FromBytes(b.as_ptr().cast(), b.len() as i64, &mut err)
        };
        check(err)?;
        Self::wrap(h)
    }
}
vertex_impl!(
    DefinitionOp,
    d::llb_DefinitionOp_Output,
    d::llb_DefinitionOp_Inputs,
    d::llb_DefinitionOp_Validate,
    d::llb_DefinitionOp_Marshal
);

//! passthrough.go: `PassthroughOp`.
use sys::passthrough as p;

use crate::state::{ConstraintsOpt, Output, State};
use crate::support::*;

handle_types!(PassthroughOp, PassthroughInputs);

/// Construct the Go `[]PassthroughInput` value consumed by passthrough.
pub fn passthrough_inputs(states: &[State], outputs: &[bool]) -> Result<PassthroughInputs> {
    if states.len() != outputs.len() {
        return Err(Error("states and outputs must have the same length".into()));
    }
    let ids = ids(states);
    let (state_ptr, len) = sl(&ids);
    let mut error = 0;
    let handle = unsafe {
        sys::interop::llb_PassthroughInputs_New(state_ptr, outputs.as_ptr(), len, &mut error)
    };
    check(error)?;
    PassthroughInputs::wrap(handle)
}

pub fn new_passthrough(
    id: &str,
    inputs: &PassthroughInputs,
    opts: &[ConstraintsOpt],
) -> Result<State> {
    let i = c(id)?;
    let o = ids(opts);
    let (pp, n) = sl(&o);
    State::wrap(unsafe { p::llb_NewPassthrough(cp(&i), inputs.id(), pp, n) })
}
pub fn new_passthrough_op(
    id: &str,
    inputs: &PassthroughInputs,
    opts: &[ConstraintsOpt],
) -> Result<PassthroughOp> {
    let i = c(id)?;
    let o = ids(opts);
    let (pp, n) = sl(&o);
    PassthroughOp::wrap(unsafe { p::llb_NewPassthroughOp(cp(&i), inputs.id(), pp, n) })
}
impl PassthroughOp {
    pub fn output_at(&self, index: i64) -> Result<Output> {
        Output::wrap(unsafe { p::llb_PassthroughOp_OutputAt(self.id(), index) })
    }
}
vertex_impl!(
    PassthroughOp,
    p::llb_PassthroughOp_Output,
    p::llb_PassthroughOp_Inputs,
    p::llb_PassthroughOp_Validate,
    p::llb_PassthroughOp_Marshal
);

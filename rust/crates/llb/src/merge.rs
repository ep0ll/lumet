//! merge.go: `MergeOp` (`llb.Merge`).
use sys::merge as m;

use crate::state::{Constraints, ConstraintsOpt, State};
use crate::support::*;

handle_types!(MergeOp);

fn state_slice(inputs: &[State]) -> Result<Raw> {
    let i = ids(inputs);
    let (ptr, len) = sl(&i);
    let mut error = 0;
    let handle = unsafe { sys::interop::llb_slice_state_new(ptr, len, &mut error) };
    check(error)?;
    Raw::new(&LLB, handle, "[]State")
}
pub fn new_merge(inputs: &[State], c_: &Constraints) -> Result<MergeOp> {
    MergeOp::wrap(unsafe { m::llb_NewMerge(state_slice(inputs)?.id(), c_.id()) })
}
pub fn merge(inputs: &[State], opts: &[ConstraintsOpt]) -> Result<State> {
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { m::llb_Merge(state_slice(inputs)?.id(), p, n) })
}
vertex_impl!(
    MergeOp,
    m::llb_MergeOp_Output,
    m::llb_MergeOp_Inputs,
    m::llb_MergeOp_Validate,
    m::llb_MergeOp_Marshal
);

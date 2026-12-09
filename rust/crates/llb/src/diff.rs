//! diff.go: `DiffOp` (`llb.Diff`).
use sys::diff as d;

use crate::state::{Constraints, ConstraintsOpt, State};
use crate::support::*;

handle_types!(DiffOp);

pub fn new_diff(lower: &State, upper: &State, c_: &Constraints) -> Result<DiffOp> {
    DiffOp::wrap(unsafe { d::llb_NewDiff(lower.id(), upper.id(), c_.id()) })
}
pub fn diff(lower: &State, upper: &State, opts: &[ConstraintsOpt]) -> Result<State> {
    let o = ids(opts);
    let (p, n) = sl(&o);
    State::wrap(unsafe { d::llb_Diff(lower.id(), upper.id(), p, n) })
}
vertex_impl!(
    DiffOp,
    d::llb_DiffOp_Output,
    d::llb_DiffOp_Inputs,
    d::llb_DiffOp_Validate,
    d::llb_DiffOp_Marshal
);

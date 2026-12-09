//! llbbuild.go: build a state by running a frontend definition.
use llb::support::{c, cp, ids, sl, Raw, Result};
use llb::{handle_types, ConstraintsOpt, Handle, Output, StateOption};
use sys::llbbuild as b;

use crate::LLBBUILD;

handle_types!(BuildOption, BuildVertex);

pub fn with_filename(name: &str) -> Result<BuildOption> {
    let s = c(name)?;
    BuildOption::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_WithFilename(cp(&s)) })
}
pub fn with_constraints(co: &ConstraintsOpt) -> Result<BuildOption> {
    BuildOption::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_WithConstraints(co.id()) })
}
/// `llbbuild.Build(opts...)` as an `llb.StateOption`.
pub fn build(opts: &[BuildOption]) -> Result<StateOption> {
    let o = ids(opts); let (p, n) = sl(&o);
    let id = unsafe { b::llb_llbbuild_Build(p, n) };
    Ok(StateOption(Raw::new(&LLBBUILD, id, "StateOption")?))
}
/// `llbbuild.NewBuildOp(source, opts...)`.
pub fn new_build_op(source: &Output, opts: &[BuildOption]) -> Result<BuildVertex> {
    let o = ids(opts); let (p, n) = sl(&o);
    BuildVertex::wrap_in(&LLBBUILD, unsafe { b::llb_llbbuild_NewBuildOp(source.id(), p, n) })
}

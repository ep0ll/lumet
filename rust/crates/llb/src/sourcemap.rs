//! sourcemap.go: source maps for error locations.
use sys::sourcemap as m;

use crate::state::{ConstraintsOpt, State};
use crate::support::*;

handle_types!(SourceMap);

pub fn new_source_map(
    st: Option<&State>,
    filename: &str,
    lang: &str,
    data: &[u8],
) -> Result<SourceMap> {
    let (f, l) = (c(filename)?, c(lang)?);
    SourceMap::wrap(unsafe {
        m::llb_NewSourceMap(
            st.map_or(0, |s| s.id()),
            cp(&f),
            cp(&l),
            data.as_ptr().cast(),
            data.len() as i64,
        )
    })
}
impl SourceMap {
    /// `SourceMap.Location(ranges)`; `ranges` is a Go `[]*pb.Range` handle.
    pub fn location(&self, ranges: &Raw) -> Result<ConstraintsOpt> {
        ConstraintsOpt::wrap(unsafe { m::llb_SourceMap_Location(self.id(), ranges.id()) })
    }
}

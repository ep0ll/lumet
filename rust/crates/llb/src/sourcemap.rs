//! sourcemap.go: source maps for error locations.
use prost::Message;
use solver::proto::pb;
use sys::sourcemap as m;

use crate::state::{ConstraintsOpt, State};
use crate::support::*;

handle_types!(SourceMap);

/// A zero-based source position compatible with BuildKit's `pb.Position`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourcePosition {
    pub line: i32,
    pub character: i32,
}

/// A source range used by `SourceMap.location`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceRange {
    pub start: SourcePosition,
    pub end: SourcePosition,
}

/// Create an opaque Go-owned `[]*pb.Range` handle from JavaScript-friendly
/// Rust values. The protobuf conversion and Go handle allocation stay on the
/// ABI side so the JS bridge never needs to understand Go runtime internals.
pub fn new_source_map_ranges(ranges: &[SourceRange]) -> Result<Raw> {
    let location = pb::Location {
        source_index: 0,
        ranges: ranges
            .iter()
            .map(|range| {
                Some(pb::Range {
                    start: Some(pb::Position {
                        line: range.start.line,
                        character: range.start.character,
                    }),
                    end: Some(pb::Position {
                        line: range.end.line,
                        character: range.end.character,
                    }),
                })
            })
            .flatten()
            .collect(),
    };
    let bytes = location.encode_to_vec();
    let mut error = 0;
    let handle = unsafe {
        m::llb_NewSourceMapRanges(bytes.as_ptr().cast(), bytes.len() as i64, &mut error)
    };
    check(error)?;
    Raw::new(&LLB, handle, "[]*pb.Range")
}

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

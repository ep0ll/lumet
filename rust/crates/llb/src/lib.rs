//! High-level async Rust API for buildkit `client/llb`, one module per Go source file.
//!
//! * Go handles (`u64`) are owned by `Raw` (Arc + Drop -> `llb_handle_free`), so every
//!   wrapper is cheap to `Clone` and `Send + Sync`.
//! * No `Context`: calls that need a `context.Context` create `context.Background()`;
//!   blocking calls are `async` (spawn_blocking). Drop the future / `tokio::time::timeout`.
//! * Go func-typed options are typed opaque handles; `ConstraintsOpt` converts into
//!   every per-source/run option kind with `.into()`.
#![allow(clippy::too_many_arguments)]

#[macro_use]
pub mod support;

pub mod r#async;
pub mod definition;
pub mod diff;
pub mod exec;
pub mod fileop;
pub mod marshal;
pub mod merge;
pub mod meta;
pub mod passthrough;
pub mod resolver;
pub mod source;
pub mod sourcemap;
pub mod state;

pub use definition::*;
pub use diff::*;
pub use exec::*;
pub use fileop::*;
pub use marshal::*;
pub use merge::*;
pub use meta::*;
pub use passthrough::*;
pub use r#async::*;
pub use resolver::*;
pub use source::*;
pub use sourcemap::*;
pub use state::*;
pub use support::{Error, Handle, Raw, Result, Runtime, LLB};

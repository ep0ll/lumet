//! Async façade exports. Go `context.Context` is represented by async Rust;
//! cancellation is performed by dropping the future or using `tokio::time::timeout`.
pub use crate::api::Opts;


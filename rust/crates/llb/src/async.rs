//! async.go: asynchronous state resolution, plus the sync->async bridge used crate-wide.
use sys::state as s;

use crate::state::State;
use crate::support::*;

handle_types!(AsyncFn);

/// Run a blocking ABI call on tokio's blocking pool.
pub async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| Error(e.to_string()))?
}

impl State {
    /// `State.Async(f)`: `f` is a Go `func(context.Context, State, *Constraints) (State, error)`
    /// handle (Go closures cannot be created from Rust through the C ABI).
    pub fn async_(&self, f: &AsyncFn) -> Result<State> {
        State::wrap(unsafe { s::llb_State_Async(self.id(), f.id()) })
    }
}

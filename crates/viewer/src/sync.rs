//! Locking the viewer's shared state (rung V.2 of GOAL.md).
//!
//! A request handler that panics is caught at the handler boundary
//! (`server.rs`) so that one bad request cannot stop the server; a mutex it
//! held is then poisoned.  The style guide bars reaching inside a poisoned
//! mutex to use what a panicking thread may have left half-changed, so
//! [`lock_or_reset`] discards the contents instead: every mutex in the
//! viewer holds a cache or an index that is rebuilt from the files on
//! demand, so a reset costs time, never an answer.

use std::sync::{Mutex, MutexGuard};

/// Locks `m`.  When it is poisoned, `reset` rebuilds its contents from
/// nothing (a cache cleared, the index re-walked) and the poison is
/// cleared, so the next request finds a sound value.
pub(crate) fn lock_or_reset<T>(m: &Mutex<T>, reset: impl FnOnce(&mut T)) -> MutexGuard<'_, T> {
    match m.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            reset(&mut guard);
            m.clear_poison();
            guard
        }
    }
}

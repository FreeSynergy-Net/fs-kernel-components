//! The lock of a state object.
//!
//! Pattern: Facade over `Mutex` – a poisoned lock still holds the state.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Lock `held`.
pub(crate) fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

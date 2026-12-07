//! The key under which Blinc keeps the state of a list (what is chosen, whether it is open, the search) of one select.
//!
//! Pattern: Object Pool — a number per select, given back when it is gone, so that the keys Blinc keeps stay as few as the
//! selects that live at one time and two selects with the same id never share a list.

use std::sync::{Mutex, PoisonError};

/// The numbers given back, and the next one never given.
static POOL: Mutex<(Vec<u64>, u64)> = Mutex::new((Vec::new(), 0));

/// A number of the pool.
pub(super) struct Slot(u64);

impl Slot {
    /// The key Blinc's state is kept under.
    pub(super) fn key(&self) -> String {
        format!("fs-select-several-{}", self.0)
    }
}

impl Default for Slot {
    fn default() -> Self {
        let mut pool = POOL.lock().unwrap_or_else(PoisonError::into_inner);
        let number = pool.0.pop().unwrap_or_else(|| {
            pool.1 += 1;
            pool.1
        });
        Self(number)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        POOL.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .push(self.0);
    }
}

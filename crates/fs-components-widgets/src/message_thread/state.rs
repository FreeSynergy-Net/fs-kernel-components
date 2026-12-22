//! What the reader opened in the thread: the long bodies shown in full and the pictures asked for.
//!
//! Pattern: Value Object (what is open, by message key) + a counter signal (Observer: the element is built again when it moves).
//! The thread owns NO input state: a typed message is the block `message-composer`'s.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use blinc_core::Signal;
use blinc_core::reactive::signal;

/// The messages whose long body is shown in full, and the messages whose picture the reader asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened {
    /// The keys of the messages shown in full.
    pub expanded: HashSet<String>,
    /// The keys of the messages whose picture was asked for.
    pub pictures: HashSet<String>,
}

/// [`Opened`] behind a lock, with the counter that tells the element to build again.
pub struct Interaction {
    opened: Mutex<Opened>,
    version: Signal<u64>,
}

impl Interaction {
    /// Nothing open yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            opened: Mutex::new(Opened::default()),
            version: signal(0_u64),
        }
    }

    /// What is open now.
    #[must_use]
    pub fn now(&self) -> Opened {
        self.opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The counter the element depends on.
    #[must_use]
    pub fn version(&self) -> Signal<u64> {
        self.version
    }

    /// The reader asked for the whole body of `key`.
    pub fn expand(&self, key: &str) {
        self.change(|o| o.expanded.insert(key.to_owned()));
    }

    /// The reader asked for the picture of `key`.
    pub fn open_picture(&self, key: &str) {
        self.change(|o| o.pictures.insert(key.to_owned()));
    }

    fn change(&self, f: impl FnOnce(&mut Opened) -> bool) {
        let changed = f(&mut self.opened.lock().unwrap_or_else(PoisonError::into_inner));
        if changed {
            self.version.update(|v| v.wrapping_add(1));
        }
    }
}

impl Default for Interaction {
    fn default() -> Self {
        Self::new()
    }
}

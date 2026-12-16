//! The latest read of the form, shared between the binding and the picture.
//!
//! Pattern: Shared State (a locked cell) – the form binding sets it on every re-read, whoever draws reads it; nothing else
//! changes it.

use std::sync::{Arc, Mutex};

use crate::FormReading;
use crate::lock::lock;

/// Pattern: Shared State – the latest [`FormReading`].
#[derive(Clone, Default)]
pub struct SharedReading(Arc<Mutex<FormReading>>);

impl SharedReading {
    /// A cell holding `reading`.
    #[must_use]
    pub fn of(reading: FormReading) -> Self {
        Self(Arc::new(Mutex::new(reading)))
    }

    /// The latest reading.
    #[must_use]
    pub fn get(&self) -> FormReading {
        lock(&self.0).clone()
    }

    /// Take a newer reading.
    pub fn set(&self, reading: FormReading) {
        *lock(&self.0) = reading;
    }
}

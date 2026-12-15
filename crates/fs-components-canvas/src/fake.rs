//! A fake holder for tests of everything that tells a view.
//!
//! Pattern: Test Double (Spy) – a real [`ViewHolder`] that also writes down every order it was told, in order.

use std::sync::{Mutex, PoisonError};

use crate::{View2d, ViewHolder, ViewOrder, Viewed, Viewport};

/// Holds a view like [`ViewHolder`] and remembers the orders.
#[derive(Debug)]
pub struct FakeHolder {
    inner: ViewHolder,
    told: Mutex<Vec<ViewOrder>>,
}

impl FakeHolder {
    /// A fake starting at `view`.
    #[must_use]
    pub fn new(view: View2d) -> Self {
        Self {
            inner: ViewHolder::new(view),
            told: Mutex::new(Vec::new()),
        }
    }

    /// The orders told so far, oldest first.
    #[must_use]
    pub fn told(&self) -> Vec<ViewOrder> {
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Viewport for FakeHolder {
    fn view(&self) -> View2d {
        self.inner.view()
    }

    fn tell(&self, order: ViewOrder) -> Viewed {
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(order.clone());
        self.inner.tell(order)
    }
}

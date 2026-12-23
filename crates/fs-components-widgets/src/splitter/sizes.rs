//! The pixel sizes of the two panes as signals the layout follows.
//!
//! Pattern: Observer — the pane containers are bound to these signals (`Div::w(Signal)`), so a moved divider patches their size in
//! place and runs the layout; no pane builder runs. The contents are drawn again once, when the divider is let go.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use blinc_core::BlincContextState;
use blinc_core::reactive::Signal;

static NEXT: AtomicU64 = AtomicU64::new(1);

/// The sizes along the axis of the first and the second pane.
#[derive(Clone)]
pub(super) struct Sizes {
    serial: u64,
    run: Arc<Mutex<f32>>,
}

impl Sizes {
    pub(super) fn new() -> Self {
        Self {
            serial: NEXT.fetch_add(1, Ordering::Relaxed),
            run: Arc::new(Mutex::new(1.0)),
        }
    }

    fn signal(&self, first: bool) -> Option<Signal<f32>> {
        if !BlincContextState::is_initialized() {
            return None;
        }
        let key = format!("fs-splitter-size-{}-{first}", self.serial);
        Some(BlincContextState::get().use_signal_keyed(&key, || 0.0f32))
    }

    /// The signal of one pane, put to its size for `run` pixels at `percent`.
    pub(super) fn bind(&self, first: bool, run: f32, percent: f64) -> Option<Signal<f32>> {
        *self.run.lock().unwrap_or_else(PoisonError::into_inner) = run;
        let signal = self.signal(first)?;
        signal.set(Self::along(first, run, percent));
        Some(signal)
    }

    /// Both panes at `percent` of the run the last `bind` was given.
    pub(super) fn follow(&self, percent: f64) {
        let run = *self.run.lock().unwrap_or_else(PoisonError::into_inner);
        for first in [true, false] {
            if let Some(signal) = self.signal(first) {
                signal.set(Self::along(first, run, percent));
            }
        }
    }

    /// The size of a pane along the axis: the first takes `percent` of `run`, the second what is left.
    pub(super) fn along(first: bool, run: f32, percent: f64) -> f32 {
        #[allow(clippy::cast_possible_truncation)]
        let along = (run * (percent / 100.0) as f32).max(0.0);
        if first { along } else { (run - along).max(0.0) }
    }
}

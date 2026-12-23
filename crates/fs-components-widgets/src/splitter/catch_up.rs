//! When the contents of the panes catch up with the divider while it is dragged.
//!
//! Pattern: Debouncer — a drag moves the pane containers at once (see `sizes.rs`); the contents are drawn again once the pointer has
//! been still for [`PAUSE_MS`], and at the latest [`CAP_MS`] after the last draw however the pointer keeps moving. The release and the
//! keys draw at once, not here. Only the contents are drawn again: the containers are signals and keep their size, the divider
//! cannot jump.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::live::Live;

/// The pointer has been still this long: the contents catch up.
pub const PAUSE_MS: u64 = 120;
/// The contents catch up at least this often while the pointer keeps moving.
pub const CAP_MS: u64 = 250;

struct Clock {
    last_move: Instant,
    last_draw: Instant,
    waiting: bool,
    /// Moved since the contents were drawn last.
    behind: bool,
}

/// The catch-up of one splitter. Clones share the clock.
#[derive(Clone)]
pub(super) struct CatchUp(Arc<Mutex<Clock>>);

impl CatchUp {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self(Arc::new(Mutex::new(Clock {
            last_move: now,
            last_draw: now,
            waiting: false,
            behind: false,
        })))
    }

    fn clock(&self) -> std::sync::MutexGuard<'_, Clock> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The contents were drawn (release, key): the cap counts from now.
    pub(super) fn drawn(&self) {
        let mut clock = self.clock();
        clock.last_draw = Instant::now();
        clock.behind = false;
    }

    /// The pointer moved the divider: draw `panes` now when the cap is reached, else when the pointer has been still.
    pub(super) fn moved(&self, panes: Live) {
        let now = Instant::now();
        let spawn = {
            let mut clock = self.clock();
            clock.last_move = now;
            clock.behind = true;
            if now.duration_since(clock.last_draw) >= Duration::from_millis(CAP_MS) {
                clock.last_draw = now;
                clock.behind = false;
                drop(clock);
                panes.refresh_now();
                return;
            }
            !std::mem::replace(&mut clock.waiting, true)
        };
        if spawn {
            let me = self.clone();
            // an operating system that refuses a thread must not panic a drag: the contents are drawn at once instead
            let started = std::thread::Builder::new()
                .name("splitter-catch-up".to_owned())
                .spawn(move || me.wait(panes));
            if started.is_err() {
                self.clock().waiting = false;
                panes.refresh_now();
            }
        }
    }

    /// Sleeps until the pointer has been still for the pause, then draws once.
    fn wait(&self, panes: Live) {
        loop {
            let still = {
                let clock = self.clock();
                Duration::from_millis(PAUSE_MS).saturating_sub(clock.last_move.elapsed())
            };
            if still.is_zero() {
                let mut clock = self.clock();
                clock.waiting = false;
                let behind = std::mem::replace(&mut clock.behind, false);
                if behind {
                    clock.last_draw = Instant::now();
                }
                drop(clock);
                if behind {
                    panes.refresh_now();
                }
                return;
            }
            std::thread::sleep(still);
        }
    }
}

//! What time it is for the loader: the time that has passed since the map was made.
//!
//! Pattern: Strategy / Port – the loader never reads the system time itself; the system stopwatch is the default and a
//! test says the time it likes (no sleeping).

use std::fmt::Debug;
use std::time::{Duration, Instant};

/// Pattern: Strategy / Port – the time that has passed since a start, as the loader needs it for its time limits.
pub trait Stopwatch: Send + Sync + Debug {
    /// The time since the start; it never goes back.
    fn elapsed(&self) -> Duration;
}

/// The system clock: counts from the moment it was made.
#[derive(Clone, Copy, Debug)]
pub struct SystemStopwatch(Instant);

impl SystemStopwatch {
    /// A stopwatch that starts now.
    #[must_use]
    pub fn start() -> Self {
        Self(Instant::now())
    }
}

impl Stopwatch for SystemStopwatch {
    fn elapsed(&self) -> Duration {
        self.0.elapsed()
    }
}

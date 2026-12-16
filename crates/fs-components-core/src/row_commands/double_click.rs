//! A double click on a row: two clicks on the SAME row within the interval.
//!
//! Pattern: State - the memory of the last click (which row, when) decides whether the next click is the second one; the clock is a
//! port ([`ClickClock`]) so a test sets the time. The interval is DATA (`data/row_commands.toml`, `double_click_ms`), never a literal.
//!
//! Blinc (tag `fs-blinc-3.5`) hands a click handler no click count (`blinc_layout` has none; its text input counts 400 ms by itself),
//! so the row views count. The first click is NOT delayed: it fires `activate` at once and the second click fires `open` (in
//! addition, not `activate` again). Platform convention (WAI-ARIA APG listbox and grid) treats a double click as the same as Enter;
//! splitting them into `activate` and `open` is our choice, so a place that binds `open` can tell a look from an edit.

use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The default interval, the text of `data/row_commands.toml`.
const DEFAULTS: &str = include_str!("../../data/row_commands.toml");

/// Why a text is no click interval.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntervalError {
    /// The text is no TOML, or has no whole number `double_click_ms` above zero.
    NoInterval,
}

impl fmt::Display for IntervalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no `double_click_ms` above zero in the row data")
    }
}

impl std::error::Error for IntervalError {}

/// The longest time between the two clicks of a double click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickInterval(Duration);

impl ClickInterval {
    /// An interval of `time`.
    pub fn of(time: Duration) -> Self {
        Self(time)
    }

    /// Read the interval from the text of a row data file (`double_click_ms = 500`).
    ///
    /// # Errors
    /// [`IntervalError`] when there is no whole number above zero.
    pub fn parse(text: &str) -> Result<Self, IntervalError> {
        let doc: toml::Table = text.parse().map_err(|_| IntervalError::NoInterval)?;
        doc.get("double_click_ms")
            .and_then(toml::Value::as_integer)
            .and_then(|ms| u64::try_from(ms).ok())
            .filter(|ms| *ms > 0)
            .map(|ms| Self(Duration::from_millis(ms)))
            .ok_or(IntervalError::NoInterval)
    }

    /// The default of the data file, read once.
    ///
    /// # Panics
    /// Only when the embedded file is malformed; a test of this crate fails first.
    pub fn standard() -> Self {
        static STANDARD: OnceLock<ClickInterval> = OnceLock::new();
        *STANDARD.get_or_init(|| {
            Self::parse(DEFAULTS).expect("data/row_commands.toml is valid (tested)")
        })
    }

    /// The time.
    pub fn time(self) -> Duration {
        self.0
    }
}

/// What "now" is for a double click: the time since some fixed start (only differences count).
pub trait ClickClock: Send + Sync {
    /// The time since the start of this clock.
    fn since_start(&self) -> Duration;
}

/// The real clock: the time since the first call.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClickClock;

impl ClickClock for SystemClickClock {
    fn since_start(&self) -> Duration {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed()
    }
}

/// The last click: the id of the row element and the time.
#[derive(Debug, Clone)]
struct Last {
    row: String,
    at: Duration,
}

/// The memory of the last click; clones share it.
type Memory = Arc<Mutex<Option<Last>>>;

/// Counts the clicks on rows and says which one is the second of a double click. Clones share the memory.
#[derive(Clone)]
pub struct DoubleClick {
    clock: Arc<dyn ClickClock>,
    within: ClickInterval,
    memory: Memory,
}

impl fmt::Debug for DoubleClick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DoubleClick")
            .field("within", &self.within)
            .finish_non_exhaustive()
    }
}

impl DoubleClick {
    /// The counter of the window: the real clock, the interval of the data file, and the one memory of the pointer (there is one
    /// pointer, so one last click; the views are drawn again after each click and must not lose it).
    pub fn shared() -> Self {
        static MEMORY: OnceLock<Memory> = OnceLock::new();
        Self {
            clock: Arc::new(SystemClickClock),
            within: ClickInterval::standard(),
            memory: Arc::clone(MEMORY.get_or_init(Memory::default)),
        }
    }

    /// A counter of its own with `clock` and `within` (what a test uses).
    pub fn new(clock: Arc<dyn ClickClock>, within: ClickInterval) -> Self {
        Self {
            clock,
            within,
            memory: Memory::default(),
        }
    }

    /// The same counter with another interval (a person's setting).
    #[must_use]
    pub fn within(mut self, within: ClickInterval) -> Self {
        self.within = within;
        self
    }

    /// A click on the row element `row`: is it the second click of a double click? A second click is used up: a third one starts again.
    pub fn click(&self, row: &str) -> bool {
        let now = self.clock.since_start();
        let mut last = self
            .memory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let second = last.as_ref().is_some_and(|l| {
            l.row == row && now.saturating_sub(l.at) <= self.within.time() && now >= l.at
        });
        *last = if second {
            None
        } else {
            Some(Last {
                row: row.to_owned(),
                at: now,
            })
        };
        second
    }
}

//! The time and size limits of tile loading, read from data.
//!
//! Pattern: Value object + Data default – the shipped values are the file `data/limits.toml`, read once as text; a
//! missing or bad row keeps the last-resort value, and the two counts are held between a floor and a ceiling in code.

use std::time::Duration;

/// Most decoded tiles kept (the last-resort value; the shipped one is in `data/limits.toml`).
pub const MOST_KEPT: usize = 256;

/// Most bytes of decoded tiles kept (the last-resort value): the cache has a bound in memory and not only in tiles.
pub const MOST_KEPT_BYTES: usize = 128 * 1024 * 1024;

/// The ceiling of both counts: a value above it is held at it, so nothing is unbounded.
pub const CEILING_REQUESTS: usize = 64;

/// The shipped limits, as text.
const SHIPPED: &str = include_str!("../data/limits.toml");

/// The time and the size limits of the loader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// A fetch that takes longer gives up its place.
    pub load_timeout: Duration,
    /// A tile that failed is asked for again after this.
    pub retry_after: Duration,
    /// Most tiles kept (decoded or failed).
    pub most_kept: usize,
    /// Most bytes of decoded tiles kept (the newest tile stays even if it alone is over this).
    pub most_bytes: usize,
    /// How many new tile requests one draw may start (held between 1 and [`CEILING_REQUESTS`]).
    pub tile_requests_per_frame: usize,
    /// How many tile requests may be alive at once, the ones that gave up their place included (held between 1 and
    /// [`CEILING_REQUESTS`]).
    pub tiles_in_flight: usize,
    /// The highest zoom of a source that does not say which levels it has.
    pub zoom_max_without_info: u8,
}

impl Limits {
    /// The values the crate falls back to when a row is missing or bad.
    fn last_resort() -> Self {
        Self {
            load_timeout: Duration::from_secs(20),
            retry_after: Duration::from_secs(30),
            most_kept: MOST_KEPT,
            most_bytes: MOST_KEPT_BYTES,
            tile_requests_per_frame: 4,
            tiles_in_flight: 8,
            zoom_max_without_info: 14,
        }
    }

    /// The limits a text of rows says (TOML, the keys of `data/limits.toml`); a missing or bad row keeps the
    /// last-resort value, and both counts are held between 1 and the ceiling.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let last = Self::last_resort();
        let Ok(table) = text.parse::<toml::Table>() else {
            return last;
        };
        let number = |key: &str| table.get(key).and_then(toml::Value::as_integer);
        let count = |key: &str, keep: usize| {
            number(key)
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(keep)
        };
        let seconds = |key: &str, keep: Duration| {
            number(key)
                .and_then(|n| u64::try_from(n).ok())
                .map_or(keep, Duration::from_secs)
        };
        Self {
            load_timeout: seconds("load_timeout_seconds", last.load_timeout),
            retry_after: seconds("retry_after_seconds", last.retry_after),
            most_kept: count("most_kept", last.most_kept),
            most_bytes: count("most_bytes", last.most_bytes),
            tile_requests_per_frame: count("tile_requests_per_frame", last.tile_requests_per_frame),
            tiles_in_flight: count("tiles_in_flight", last.tiles_in_flight),
            zoom_max_without_info: number("zoom_max_without_info")
                .and_then(|n| u8::try_from(n).ok())
                .unwrap_or(last.zoom_max_without_info),
        }
        .clamped()
    }

    /// The same limits with both counts held between 1 and [`CEILING_REQUESTS`]: never 0, never unbounded.
    #[must_use]
    pub fn clamped(mut self) -> Self {
        self.tile_requests_per_frame = self.tile_requests_per_frame.clamp(1, CEILING_REQUESTS);
        self.tiles_in_flight = self.tiles_in_flight.clamp(1, CEILING_REQUESTS);
        self
    }
}

impl Default for Limits {
    /// The shipped file (`data/limits.toml`).
    fn default() -> Self {
        Self::from_text(SHIPPED)
    }
}

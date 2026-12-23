//! The moment of a message and its day in the zone of the reader.
//!
//! Pattern: Value Object (a [`Day`]) + Adapter (RFC 3339 text in, chrono's reading, the reader's offset applied): the zone is the
//! reader's ([`UtcOffset`] of the viewer, UTC without one), never the one the message was written in. The words of a day come from
//! the shared date names of the context (`DrawCtx::dates`); this file formats nothing.

use chrono::{DateTime, Datelike};
use fs_components_form::{form_view::DrawCtx, viewer::UtcOffset};
use fs_kernel_words::Width;

/// A calendar day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    year: i32,
    month: u8,
    of_month: u8,
}

/// The moment of `sent` (RFC 3339) as seconds since 1970-01-01 UTC; none for a text that is no moment.
#[must_use]
pub fn instant(sent: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(sent.trim())
        .ok()
        .map(|t| t.timestamp())
}

impl Day {
    /// The day of the moment `unix` on the wall clock of `offset`.
    #[must_use]
    pub fn of(unix: i64, offset: UtcOffset) -> Option<Self> {
        let wall = DateTime::from_timestamp(unix.checked_add(i64::from(offset.seconds()))?, 0)?;
        Some(Self {
            year: wall.year(),
            month: u8::try_from(wall.month()).ok()?,
            of_month: u8::try_from(wall.day()).ok()?,
        })
    }

    /// The heading of the day, in the language of the reader (the shared date names).
    #[must_use]
    pub fn title(self, ctx: &DrawCtx) -> String {
        ctx.dates
            .day_title(self.year, self.month, self.of_month, Width::Long)
    }
}

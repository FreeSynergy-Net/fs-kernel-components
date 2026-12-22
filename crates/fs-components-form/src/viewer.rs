//! Who is looking, and in which zone: [`Viewer`], a part of `DrawCtx`.
//!
//! Pattern: Parameter Object with Null object – the host says once WHO reads the page (the actor, by reference) and where the reader's
//! wall clock is ([`UtcOffset`]); a component that must tell "mine" from "the others'" or cut a day at midnight asks the viewer, and
//! never reads a field of the data for it. A context without a viewer ([`DrawCtx::new`](crate::form_view::DrawCtx::new)) has none:
//! nothing is then "mine", and days are cut at UTC midnight.

use fs_kernel_types::{BasicValue, Reference};

/// The most seconds a wall clock may differ from UTC (a day, not included).
const DAY_SECONDS: i32 = 86_400;

/// The offset of the wall clock of the reader from UTC, in whole minutes (a fixed offset, no zone database: a zone that changes its
/// offset during the year needs the host to hand the offset of the moment; card in `CHECKLIST.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UtcOffset(i32);

impl UtcOffset {
    /// UTC itself.
    pub const UTC: Self = Self(0);

    /// The offset of `minutes` east of UTC; `None` when it reaches a whole day or more.
    #[must_use]
    pub fn east_minutes(minutes: i16) -> Option<Self> {
        let seconds = i32::from(minutes) * 60;
        (seconds.abs() < DAY_SECONDS).then_some(Self(seconds))
    }

    /// The offset in seconds east of UTC (always inside one day).
    #[must_use]
    pub const fn seconds(self) -> i32 {
        self.0
    }
}

/// The reader of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Viewer {
    actor: Reference,
    offset: UtcOffset,
}

impl Viewer {
    /// The reader `actor` (the reference of their account) whose wall clock is `offset`.
    #[must_use]
    pub fn new(actor: Reference, offset: UtcOffset) -> Self {
        Self { actor, offset }
    }

    /// Whether `reference` (text of a channel) names the reader. A text that is no reference names nobody.
    #[must_use]
    pub fn is(&self, reference: &str) -> bool {
        Reference::parse(reference).is_ok_and(|other| other == self.actor)
    }

    /// The offset of the reader's wall clock.
    #[must_use]
    pub const fn offset(&self) -> UtcOffset {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offset_stays_inside_one_day() {
        assert_eq!(
            UtcOffset::east_minutes(120).map(UtcOffset::seconds),
            Some(7200)
        );
        assert!(UtcOffset::east_minutes(-1440).is_none());
        assert!(UtcOffset::east_minutes(1439).is_some());
    }

    #[test]
    fn the_viewer_knows_only_their_own_reference() {
        let me = Reference::parse("urn:x:me").expect("a reference");
        let viewer = Viewer::new(me, UtcOffset::UTC);
        assert!(viewer.is("urn:x:me"));
        assert!(!viewer.is("urn:x:you"));
        assert!(!viewer.is("not a reference"));
    }
}

//! What a mounted component can do, asked of the handle.
//!
//! Pattern: Extension Object – a host that holds only the mounted handle reaches every capability from here.

use super::{ChoosesFrom, Edits, Groups, Links, OnTimeline, Orders, Pages, ShowsMany, Viewport};
use super::{Listing, Told, both, done};

/// Pattern: Extension Object – one entry per capability trait the component implements. The states are
/// reached only through `HasState::states()` (A6.4): one way to the states of a handle, never a Null Object that swallows a `No`.
#[derive(Clone, Copy)]
pub struct Capabilities<'a> {
    /// Many items.
    pub shows_many: Option<&'a dyn ShowsMany>,
    /// Groups.
    pub groups: Option<&'a dyn Groups>,
    /// Ordering.
    pub orders: Option<&'a dyn Orders>,
    /// Links.
    pub links: Option<&'a dyn Links>,
    /// A timeline.
    pub on_timeline: Option<&'a dyn OnTimeline>,
    /// Choosing.
    pub chooses_from: Option<&'a dyn ChoosesFrom>,
    /// Paging.
    pub pages: Option<&'a dyn Pages>,
    /// Editing.
    pub edits: Option<&'a dyn Edits>,
    /// A pannable, zoomable view.
    pub viewport: Option<&'a dyn Viewport>,
}

impl Capabilities<'_> {
    /// No capability (honest: only `None`s).
    pub const NONE: Capabilities<'static> = Capabilities {
        shows_many: None,
        groups: None,
        orders: None,
        links: None,
        on_timeline: None,
        chooses_from: None,
        pages: None,
        edits: None,
        viewport: None,
    };

    /// Tell every reported capability its part of `listing`, in field order; the answers joined with `Ruling::and`. The
    /// ONE place that fans out (A6.1).
    pub fn renew(&self, listing: &Listing) -> Told {
        let answers = [
            self.shows_many.map(|c| c.many().renew(listing)),
            self.groups.map(|c| c.grouping().renew(listing)),
            self.orders.map(|c| c.order().renew(listing)),
            self.links.map(|c| c.edges().renew(listing)),
            self.on_timeline.map(|c| c.window().renew(listing)),
            self.chooses_from.map(|c| c.picks().renew(listing)),
        ];
        answers.into_iter().flatten().fold(done(false), both)
    }
}

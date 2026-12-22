//! What a mounted component can do, asked of the handle.
//!
//! Pattern: Extension Object – a host that holds only the mounted handle reaches every capability from here.

use super::{
    ChoosesFrom, Edits, Groups, Links, OnTimeline, Orders, Pages, ShowsMany, Sorts, Viewport,
};
use super::{Listing, Told, both, done};
use crate::component::CapabilityName;
use fs_kernel_types::contract_name::CheckedName;

/// Pattern: Extension Object (with a Builder from [`Capabilities::NONE`]: `NONE.with_edits(self)`; `non_exhaustive`, so a new
/// capability is never a break again) – one entry per capability trait the component implements. The states are
/// reached only through `HasState::states()` (A6.4): one way to the states of a handle, never a Null Object that swallows a `No`.
#[derive(Clone, Copy)]
#[non_exhaustive]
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
    /// Sorting by a column head.
    pub sorts: Option<&'a dyn Sorts>,
}

impl<'a> Capabilities<'a> {
    /// With the capability `shows_many` reported.
    #[must_use]
    pub const fn with_shows_many(mut self, capability: &'a dyn ShowsMany) -> Self {
        self.shows_many = Some(capability);
        self
    }

    /// With the capability `groups` reported.
    #[must_use]
    pub const fn with_groups(mut self, capability: &'a dyn Groups) -> Self {
        self.groups = Some(capability);
        self
    }

    /// With the capability `orders` reported.
    #[must_use]
    pub const fn with_orders(mut self, capability: &'a dyn Orders) -> Self {
        self.orders = Some(capability);
        self
    }

    /// With the capability `links` reported.
    #[must_use]
    pub const fn with_links(mut self, capability: &'a dyn Links) -> Self {
        self.links = Some(capability);
        self
    }

    /// With the capability `on_timeline` reported.
    #[must_use]
    pub const fn with_on_timeline(mut self, capability: &'a dyn OnTimeline) -> Self {
        self.on_timeline = Some(capability);
        self
    }

    /// With the capability `chooses_from` reported.
    #[must_use]
    pub const fn with_chooses_from(mut self, capability: &'a dyn ChoosesFrom) -> Self {
        self.chooses_from = Some(capability);
        self
    }

    /// With the capability `pages` reported.
    #[must_use]
    pub const fn with_pages(mut self, capability: &'a dyn Pages) -> Self {
        self.pages = Some(capability);
        self
    }

    /// With the capability `edits` reported.
    #[must_use]
    pub const fn with_edits(mut self, capability: &'a dyn Edits) -> Self {
        self.edits = Some(capability);
        self
    }

    /// With the capability `viewport` reported.
    #[must_use]
    pub const fn with_viewport(mut self, capability: &'a dyn Viewport) -> Self {
        self.viewport = Some(capability);
        self
    }
}

impl<'a> Capabilities<'a> {
    /// With the capability `sorts` reported.
    #[must_use]
    pub const fn with_sorts(mut self, capability: &'a dyn Sorts) -> Self {
        self.sorts = Some(capability);
        self
    }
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
        sorts: None,
    };

    /// The capabilities this handle reports, by the words of the fields (`shows-many`, `pages` ...), in field order: the ONE
    /// place that names them, so a declared list (`has` of a block) is compared with what is implemented.
    #[must_use]
    pub fn names(&self) -> Vec<CapabilityName> {
        [
            (self.shows_many.is_some(), "shows-many"),
            (self.groups.is_some(), "groups"),
            (self.orders.is_some(), "orders"),
            (self.links.is_some(), "links"),
            (self.on_timeline.is_some(), "on-timeline"),
            (self.chooses_from.is_some(), "chooses-from"),
            (self.pages.is_some(), "pages"),
            (self.edits.is_some(), "edits"),
            (self.sorts.is_some(), "sorts"),
        ]
        .into_iter()
        .filter(|(there, _)| *there)
        .filter_map(|(_, word)| CapabilityName::parse(word).ok())
        .collect()
    }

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

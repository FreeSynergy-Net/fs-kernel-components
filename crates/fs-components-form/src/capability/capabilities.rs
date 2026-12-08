//! What a mounted component can do, asked of the handle.
//!
//! Pattern: Extension Object – a host that holds only the mounted handle reaches every capability from here.

use super::{ChoosesFrom, Edits, Groups, Links, OnTimeline, Orders, Pages, ShowsMany};
use crate::state::States;

/// Pattern: Extension Object – one entry per capability trait the component implements, and its states.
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
    /// Every mounted component has states.
    pub states: &'a States,
}

impl Capabilities<'_> {
    /// No capability, and the states that keep nothing (Null Object). A component with states reports its own.
    pub const NONE: Capabilities<'static> = Capabilities {
        shows_many: None,
        groups: None,
        orders: None,
        links: None,
        on_timeline: None,
        chooses_from: None,
        pages: None,
        edits: None,
        states: &States::NONE,
    };
}

//! Items in groups.
//!
//! Pattern: Mixin over a State object – heads, membership, folding and counts live in [`Grouping`]. Limits and lane plans
//! are board-only and not here.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use fs_types::value_kind::Canonical;

use super::{Listing, Told};
use crate::component::{ItemKey, Mounted, ViewState};

/// Pattern: Value Object – the identity of one group head: the value of the grouping part (a status word, a person, a
/// day); `None` is the group "without a value".
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupKey(Option<Canonical>);

impl GroupKey {
    /// The group of `value`.
    pub fn new(value: Option<Canonical>) -> Self {
        Self(value)
    }

    /// The value of the head.
    pub fn value(&self) -> Option<&Canonical> {
        self.0.as_ref()
    }
}

/// Pattern: Value Object – how many items a group has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupCount {
    /// Shown now.
    pub shown: usize,
    /// There but not shown.
    pub hidden: usize,
}

/// What a [`Listing`] brings to [`Grouping`]: the heads in order and the group of each item.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
#[derive(Default)]
struct Shape {
    heads: Vec<GroupKey>,
    member_of: HashMap<ItemKey, GroupKey>,
}

/// Pattern: State – the groups of a set, written once for every component.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Grouping {
    shape: Mutex<Shape>,
    collapsed: Mutex<HashSet<GroupKey>>,
}

impl Default for Grouping {
    fn default() -> Self {
        Self::new()
    }
}

impl Grouping {
    /// No groups yet, all open; the heads come only through [`Grouping::renew`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            shape: Mutex::new(Shape::default()),
            collapsed: Mutex::new(HashSet::new()),
        }
    }

    /// Take the heads and membership of `listing` (replaced); the collapsed set is kept whole, also for heads that
    /// vanished (view state is never lost; a vanished head counts 0).
    pub fn renew(&self, listing: &Listing) -> Told {
        todo!("CV-3d body: {}", listing.heads().len())
    }

    /// The heads in order.
    pub fn heads(&self) -> Vec<GroupKey> {
        todo!("CV-3d body")
    }

    /// The group of `item`.
    pub fn group_of(&self, item: &ItemKey) -> Option<GroupKey> {
        todo!("CV-3d body: {item:?}")
    }

    /// The count of `group`.
    pub fn count(&self, group: &GroupKey) -> GroupCount {
        todo!("CV-3d body: {group:?}")
    }

    /// Close `group`.
    pub fn collapse(&self, group: &GroupKey) -> Told {
        todo!("CV-3d body: {group:?}")
    }

    /// Open `group`.
    pub fn expand(&self, group: &GroupKey) -> Told {
        todo!("CV-3d body: {group:?}")
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3d body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3d body: {view:?}")
    }
}

/// Pattern: Mixin over a State object – grouping.
pub trait Groups: Mounted {
    /// The ONE accessor a component writes.
    fn grouping(&self) -> &Grouping;

    /// Close `group`.
    fn collapse(&self, group: &GroupKey) -> Told {
        self.grouping().collapse(group)
    }

    /// Open `group`.
    fn expand(&self, group: &GroupKey) -> Told {
        self.grouping().expand(group)
    }
}

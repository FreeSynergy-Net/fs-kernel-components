//! Items in groups.
//!
//! Pattern: Mixin over a State object – heads, membership, folding and counts live in [`Grouping`]. Limits and lane plans
//! are board-only and not here.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::Told;
use crate::component::{ItemKey, Mounted, word_name};

word_name!(
    /// The identity of one group head.
    GroupKey
);

/// Pattern: Value Object – how many items a group has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupCount {
    /// Shown now.
    pub shown: usize,
    /// There but not shown.
    pub hidden: usize,
}

/// Pattern: State – the groups of a set.
pub trait Grouping: Send + Sync {
    /// The heads in order.
    fn heads(&self) -> Vec<GroupKey>;

    /// The group of `item`.
    fn group_of(&self, item: &ItemKey) -> Option<GroupKey>;

    /// The count of `group`.
    fn count(&self, group: &GroupKey) -> GroupCount;

    /// Close `group`.
    fn collapse(&self, group: &GroupKey) -> Told;

    /// Open `group`.
    fn expand(&self, group: &GroupKey) -> Told;
}

/// Pattern: Mixin over a State object – grouping.
pub trait Groups: Mounted {
    /// The ONE accessor a component writes.
    fn grouping(&self) -> &dyn Grouping;

    /// Close `group`.
    fn collapse(&self, group: &GroupKey) -> Told {
        self.grouping().collapse(group)
    }

    /// Open `group`.
    fn expand(&self, group: &GroupKey) -> Told {
        self.grouping().expand(group)
    }
}

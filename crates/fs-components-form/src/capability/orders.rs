//! Moving items.
//!
//! Pattern: Mixin over a State object – what is carried and where it may go lives in [`Order`]; the value is asked, the
//! component never decides.

use super::{GroupKey, Told};
use crate::component::{ItemKey, Mounted};
use crate::key::KeyEvent;

/// Pattern: Value Object – where a carried item would go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// Into this group, if the set is grouped.
    pub group: Option<GroupKey>,
    /// Before this item; `None` = at the end.
    pub before: Option<ItemKey>,
}

/// Pattern: State – the order of a set and the drag lifecycle.
pub trait Order: Send + Sync {
    /// What is carried now.
    fn carried(&self) -> Option<ItemKey>;

    /// Start carrying `item`.
    fn lift(&self, item: &ItemKey) -> Told;

    /// May the carried item go to `to`? A `No` is what the refusal shows.
    fn may_go(&self, to: &Destination) -> Told;

    /// Put it there.
    fn put(&self, to: &Destination) -> Told;

    /// Put it back.
    fn cancel(&self) -> Told;

    /// The keyboard move.
    fn key(&self, key: KeyEvent) -> Told;
}

/// Pattern: Mixin over a State object – ordering by drag or keys.
pub trait Orders: Mounted {
    /// The ONE accessor a component writes.
    fn order(&self) -> &dyn Order;

    /// Start carrying `item`.
    fn lift(&self, item: &ItemKey) -> Told {
        self.order().lift(item)
    }

    /// Put the carried item at `to`.
    fn put(&self, to: &Destination) -> Told {
        self.order().put(to)
    }

    /// Put it back.
    fn cancel(&self) -> Told {
        self.order().cancel()
    }
}

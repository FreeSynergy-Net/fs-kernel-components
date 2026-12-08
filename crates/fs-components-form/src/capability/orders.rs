//! Moving items.
//!
//! Pattern: Mixin over a State object – what is carried and where it may go lives in [`Order`]; the value is asked, the
//! component never decides.

use std::sync::{Arc, Mutex};

use super::{GroupKey, Listing, Told};
use crate::component::{ItemKey, Mounted, ViewState};
use crate::form_write::FormWrite;
use crate::key::KeyEvent;

/// Pattern: Value Object – where a carried item would go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// Into this group, if the set is grouped.
    pub group: Option<GroupKey>,
    /// Before this item; `None` = at the end.
    pub before: Option<ItemKey>,
}

/// Pattern: State – the order of a set and the drag lifecycle, written once for every component. Whether it may go is asked
/// with `FormWrite::may_fire` (trigger `drop`), putting it fires `drop`: there is no own "may" port.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Order {
    sink: Arc<dyn FormWrite>,
    carried: Mutex<Option<ItemKey>>,
}

impl Order {
    /// An order with nothing carried.
    pub fn new(sink: Arc<dyn FormWrite>) -> Self {
        Self {
            sink,
            carried: Mutex::new(None),
        }
    }

    /// Take the items of `listing`: a carried item that vanished is dropped (carry cancelled, nothing sent).
    pub fn renew(&self, listing: &Listing) -> Told {
        todo!("CV-3d body: {}", listing.items().len())
    }

    /// What is carried now.
    pub fn carried(&self) -> Option<ItemKey> {
        todo!("CV-3d body")
    }

    /// Start carrying `item`.
    pub fn lift(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// May the carried item go to `to`? A `No` is what the refusal shows.
    pub fn may_go(&self, to: &Destination) -> Told {
        todo!("CV-3d body: {to:?}")
    }

    /// Put it there.
    pub fn put(&self, to: &Destination) -> Told {
        todo!("CV-3d body: {to:?}")
    }

    /// Put it back.
    pub fn cancel(&self) -> Told {
        todo!("CV-3d body")
    }

    /// The keyboard move.
    pub fn key(&self, key: KeyEvent) -> Told {
        todo!("CV-3d body: {key:?}")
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

/// Pattern: Mixin over a State object – ordering by drag or keys.
pub trait Orders: Mounted {
    /// The ONE accessor a component writes.
    fn order(&self) -> &Order;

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

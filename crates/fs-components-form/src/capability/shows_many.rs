//! Showing many items and choosing among them.
//!
//! Pattern: Mixin over a State object – the items in order, the current one and the selection live in [`Selection`].

use super::Told;
use crate::component::{ItemKey, Mounted};
use crate::key::KeyEvent;

/// Pattern: Value Object – the items chosen, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picked(pub Vec<ItemKey>);

/// Pattern: State – the items in order and what is selected; it tells the value's commands and the page scope.
pub trait Selection: Send + Sync {
    /// The items in order.
    fn items(&self) -> Vec<ItemKey>;

    /// The item the keyboard is on.
    fn current(&self) -> Option<ItemKey>;

    /// The selected items.
    fn selected(&self) -> Picked;

    /// Select `item`.
    fn select(&self, item: &ItemKey) -> Told;

    /// Open or run `item` (click, Enter; in 3D: `picked`).
    fn activate(&self, item: &ItemKey) -> Told;

    /// Ask for the context menu of `item`.
    fn menu(&self, item: &ItemKey) -> Told;

    /// A key of the roving rule.
    fn key(&self, key: KeyEvent) -> Told;
}

/// Pattern: Mixin over a State object – many items.
pub trait ShowsMany: Mounted {
    /// The ONE accessor a component writes.
    fn many(&self) -> &dyn Selection;

    /// Select `item`.
    fn select(&self, item: &ItemKey) -> Told {
        self.many().select(item)
    }

    /// Activate `item`.
    fn activate(&self, item: &ItemKey) -> Told {
        self.many().activate(item)
    }

    /// The menu of `item`.
    fn menu(&self, item: &ItemKey) -> Told {
        self.many().menu(item)
    }
}

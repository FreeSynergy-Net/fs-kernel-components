//! The items of a canvas.
//!
//! Pattern: State – the keys and placements the module last told; the module is the truth, the canvas only keeps what it was
//! told and answers questions about it (which item is under a point, which lie inside a box).

use std::sync::Mutex;

use fs_components_form::capability::{Done, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::Reason;
use fs_components_form::view2d::{Bounds, Point};

use crate::Placement;
use crate::lock::lock;

/// Pattern: State – the items and where they are.
#[derive(Default)]
pub struct Items {
    entries: Mutex<Vec<(ItemKey, Placement)>>,
}

impl Items {
    /// No items yet; they come through [`Items::renew`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Take the items of one read (replaced: the module's data is the truth).
    pub fn renew(&self, items: Vec<(ItemKey, Placement)>) -> Told {
        let mut held = lock(&self.entries);
        let changed = held.as_slice() != items.as_slice();
        *held = items;
        Told::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }

    /// Put an item that is here at a new placement; an item that is not here is a `No`.
    pub fn place(&self, item: &ItemKey, placement: Placement) -> Told {
        let mut held = lock(&self.entries);
        let Some(entry) = held.iter_mut().find(|(key, _)| key == item) else {
            return Told::No(Reason::refused(404, "no-such-item"));
        };
        let changed = entry.1 != placement;
        entry.1 = placement;
        Told::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }

    /// The placement of `item`.
    pub fn placement(&self, item: &ItemKey) -> Option<Placement> {
        lock(&self.entries)
            .iter()
            .find(|(key, _)| key == item)
            .map(|(_, placement)| *placement)
    }

    /// Every item with its placement, in the order told.
    pub fn all(&self) -> Vec<(ItemKey, Placement)> {
        lock(&self.entries).clone()
    }

    /// The item on top at `at`: the highest layer, and the later one when layers are equal.
    pub fn at(&self, at: Point) -> Option<ItemKey> {
        lock(&self.entries)
            .iter()
            .filter(|(_, placement)| placement.bounds().contains(at))
            .max_by_key(|(_, placement)| placement.layer())
            .map(|(key, _)| key.clone())
    }

    /// Every item that lies whole inside `inside`.
    pub fn within(&self, inside: &Bounds) -> Vec<ItemKey> {
        lock(&self.entries)
            .iter()
            .filter(|(_, p)| inside.contains(p.bounds().min()) && inside.contains(p.bounds().max()))
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// The corners of every item (what a fit shows).
    pub fn corners(&self) -> Vec<Point> {
        lock(&self.entries)
            .iter()
            .flat_map(|(_, p)| [p.bounds().min(), p.bounds().max()])
            .collect()
    }
}

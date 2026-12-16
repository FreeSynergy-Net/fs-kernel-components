//! The items of a canvas.
//!
//! Pattern: State – the keys and placements the module last told; the module is the truth, the canvas only keeps what it was
//! told and answers questions about it (which item is under a point, which lie inside a box).

use std::sync::Mutex;

use fs_components_form::capability::{Done, Told};
use fs_components_form::component::ItemKey;
use fs_components_form::state::Reason;
use fs_components_form::view2d::{Bounds, Point};

use crate::lock::lock;
use crate::{Band, Class, Placement, StackOrder};

/// Pattern: State – the items and where they are.
#[derive(Default)]
pub struct Items {
    entries: Mutex<Vec<(ItemKey, Placement)>>,
    classes: Mutex<Vec<(ItemKey, Class)>>,
}

/// Pattern: Value Object – one item as it is drawn: its key, place and band.
#[derive(Clone, Debug, PartialEq)]
pub struct Stacked {
    /// The item.
    pub key: ItemKey,
    /// Where it lies.
    pub placement: Placement,
    /// The band it is drawn in.
    pub band: Band,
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

    /// Take the sorts of the items (what is not named is a plain item).
    pub fn classify(&self, classes: Vec<(ItemKey, Class)>) {
        *lock(&self.classes) = classes;
    }

    /// The sort of `item`.
    pub fn class(&self, item: &ItemKey) -> Class {
        lock(&self.classes)
            .iter()
            .find(|(key, _)| key == item)
            .map_or(Class::Item, |(_, class)| *class)
    }

    /// Every item, back to front under `order`: by band (the `chosen` ones are in the chosen band), then by layer, then in
    /// the order told. What is drawn last lies on top.
    pub fn stacked(&self, order: &StackOrder, chosen: &[ItemKey]) -> Vec<Stacked> {
        let mut all: Vec<Stacked> = lock(&self.entries)
            .iter()
            .map(|(key, placement)| Stacked {
                key: key.clone(),
                placement: *placement,
                band: if chosen.contains(key) {
                    Band::Chosen
                } else if self.class(key) == Class::Note {
                    Band::Notes
                } else {
                    Band::Items
                },
            })
            .collect();
        all.sort_by_key(|entry| (order.rank(entry.band), entry.placement.layer()));
        all
    }

    /// The item on top at `at` within `band`: what is drawn last there.
    pub fn at_in(
        &self,
        at: Point,
        band: Band,
        order: &StackOrder,
        chosen: &[ItemKey],
    ) -> Option<ItemKey> {
        self.stacked(order, chosen)
            .into_iter()
            .rev()
            .find(|entry| entry.band == band && entry.placement.bounds().contains(at))
            .map(|entry| entry.key)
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

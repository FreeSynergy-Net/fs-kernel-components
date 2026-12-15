//! The selection of a canvas.
//!
//! Pattern: State – what is selected: items and connectors, two kinds side by side (a connector is not an item). The
//! selection logic is written here once.

use std::sync::Mutex;

use fs_components_form::capability::{Done, Edge, Told};
use fs_components_form::component::ItemKey;

use crate::Target;
use crate::lock::lock;

/// Pattern: State – the selected items and connectors.
#[derive(Default)]
pub struct Chosen {
    held: Mutex<Vec<Target>>,
}

impl Chosen {
    /// Nothing selected.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Select exactly `targets` (none = clear); a target told twice counts once.
    pub fn replace(&self, targets: Vec<Target>) -> Told {
        let mut next: Vec<Target> = Vec::with_capacity(targets.len());
        for target in targets {
            if !next.contains(&target) {
                next.push(target);
            }
        }
        let mut held = lock(&self.held);
        let changed = *held != next;
        *held = next;
        Told::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }

    /// Forget what the module no longer has.
    pub fn keep_only(&self, items: &[ItemKey], edges: &[Edge]) -> Told {
        let mut held = lock(&self.held);
        let before = held.len();
        held.retain(|target| match target {
            Target::Item(item) => items.contains(item),
            Target::Connector(edge) => edges.contains(edge),
        });
        Told::Yes(if held.len() == before {
            Done::Unchanged
        } else {
            Done::Changed
        })
    }

    /// Everything selected, in the order selected.
    pub fn all(&self) -> Vec<Target> {
        lock(&self.held).clone()
    }

    /// The selected items.
    pub fn items(&self) -> Vec<ItemKey> {
        lock(&self.held)
            .iter()
            .filter_map(|target| match target {
                Target::Item(item) => Some(item.clone()),
                Target::Connector(_) => None,
            })
            .collect()
    }

    /// The selected connectors.
    pub fn connectors(&self) -> Vec<Edge> {
        lock(&self.held)
            .iter()
            .filter_map(|target| match target {
                Target::Connector(edge) => Some(edge.clone()),
                Target::Item(_) => None,
            })
            .collect()
    }
}

//! The anchors of the connectors.
//!
//! Pattern: State – the two ends of each connector as the owner last told; an edge that is not named has both ends `Auto`.
//! The owner is the truth, the canvas keeps what it was told.

use std::sync::Mutex;

use fs_components_form::capability::Edge;

use crate::Ends;
use crate::lock::lock;

/// Pattern: State – the ends of the edges.
#[derive(Default)]
pub struct Anchored {
    entries: Mutex<Vec<(Edge, Ends)>>,
}

impl Anchored {
    /// Take the ends of one read (replaced).
    pub fn renew(&self, entries: Vec<(Edge, Ends)>) {
        *lock(&self.entries) = entries;
    }

    /// Keep the ends of a connector just made (the owner's next read replaces them).
    pub fn remember(&self, edge: &Edge, ends: Ends) {
        let mut held = lock(&self.entries);
        held.retain(|(e, _)| !(e.from == edge.from && e.to == edge.to));
        held.push((edge.clone(), ends));
    }

    /// The ends of `edge` (both `Auto` when none are told).
    pub fn of(&self, edge: &Edge) -> Ends {
        lock(&self.entries)
            .iter()
            .find(|(held, _)| held.from == edge.from && held.to == edge.to)
            .map(|(_, ends)| *ends)
            .unwrap_or_default()
    }
}

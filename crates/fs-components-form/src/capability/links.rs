//! Edges between items.
//!
//! Pattern: Mixin over a State object – parent/child and depends-on live in [`Edges`], with the refusal of a cycle.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::Told;
use crate::component::{ItemKey, Mounted, word_name};

word_name!(
    /// The kind of a link (the relation words of RFC 9253).
    LinkKind
);

/// Pattern: Value Object – one edge.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Edge {
    /// From this item.
    pub from: ItemKey,
    /// To this item.
    pub to: ItemKey,
    /// What the edge means.
    pub kind: LinkKind,
}

/// Pattern: State – the edges of a set.
pub trait Edges: Send + Sync {
    /// Every edge that starts or ends at `item`.
    fn of(&self, item: &ItemKey) -> Vec<Edge>;

    /// Add `edge`; a cycle is a `No`.
    fn link(&self, edge: &Edge) -> Told;

    /// Take `edge` away.
    fn unlink(&self, edge: &Edge) -> Told;

    /// Go to the other end.
    fn follow(&self, edge: &Edge) -> Told;
}

/// Pattern: Mixin over a State object – linked items.
pub trait Links: Mounted {
    /// The ONE accessor a component writes.
    fn edges(&self) -> &dyn Edges;

    /// Add `edge`.
    fn link(&self, edge: &Edge) -> Told {
        self.edges().link(edge)
    }

    /// Follow `edge`.
    fn follow(&self, edge: &Edge) -> Told {
        self.edges().follow(edge)
    }
}

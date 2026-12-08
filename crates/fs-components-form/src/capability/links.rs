//! Edges between items.
//!
//! Pattern: Mixin over a State object – parent/child and depends-on live in [`Edges`], with the refusal of a cycle.

use std::sync::Mutex;

use fs_kernel_decision::Ruling;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Listing, Told};
use crate::component::{ItemKey, Mounted, ViewState, word_name};
use crate::state::Reason;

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

/// Pattern: State – the edges of a set; the refusal of a cycle is written once, here.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Edges {
    edges: Mutex<Vec<Edge>>,
}

impl Default for Edges {
    fn default() -> Self {
        Self::new()
    }
}

impl Edges {
    /// No edges yet; they come only through [`Edges::renew`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            edges: Mutex::new(Vec::new()),
        }
    }

    /// Take the edges of `listing` (replaced: the module's data is the truth; the cycle refusal stays on `link` only).
    pub fn renew(&self, listing: &Listing) -> Told {
        todo!("CV-3d body: {}", listing.edges().len())
    }


    /// Every edge that starts or ends at `item`.
    pub fn of(&self, item: &ItemKey) -> Vec<Edge> {
        todo!("CV-3d body: {item:?}")
    }

    /// Add `edge`; a cycle is a `No`.
    pub fn link(&self, edge: &Edge) -> Told {
        todo!("CV-3d body: {edge:?}")
    }

    /// Take `edge` away.
    pub fn unlink(&self, edge: &Edge) -> Told {
        todo!("CV-3d body: {edge:?}")
    }

    /// Go along `edge`: the answer is the other end.
    pub fn follow(&self, edge: &Edge) -> Ruling<ItemKey, Reason> {
        todo!("CV-3d body: {edge:?}")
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

/// Pattern: Mixin over a State object – linked items.
pub trait Links: Mounted {
    /// The ONE accessor a component writes.
    fn edges(&self) -> &Edges;

    /// Add `edge`.
    fn link(&self, edge: &Edge) -> Told {
        self.edges().link(edge)
    }

    /// Follow `edge`.
    fn follow(&self, edge: &Edge) -> Ruling<ItemKey, Reason> {
        self.edges().follow(edge)
    }
}

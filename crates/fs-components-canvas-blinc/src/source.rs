//! What the widget reads from the owner of the items.
//!
//! Pattern: Port (Strategy) – the module behind the canvas answers what the items are, where they lie, what joins them and
//! what each looks like; the widget reads it after every order and never keeps the truth itself.

use fs_components_canvas::{Ends, Placement};
use fs_components_form::capability::Edge;
use fs_components_form::component::ItemKey;

use crate::Face;

/// Pattern: Value Object – one read of the module: the items with their placements and the connectors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// The items.
    pub items: Vec<(ItemKey, Placement)>,
    /// The connectors.
    pub edges: Vec<Edge>,
    /// How the ends of the connectors are held (none named = both ends auto).
    pub ends: Vec<(Edge, Ends)>,
}

/// Pattern: Port – the owner of the items, as the widget sees it.
pub trait CanvasSource: Send + Sync {
    /// Everything on the canvas now.
    fn read(&self) -> Reading;

    /// What `item` looks like.
    fn face(&self, item: &ItemKey) -> Face;
}

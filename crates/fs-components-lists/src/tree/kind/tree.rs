//! The trait of the tree kind.
//!
//! Pattern: Composite (widget kind) – see [`Tree`].

use fs_components_core::flat::FlatCtx;
use fs_components_form::capability::{Links, Told};
use fs_components_form::component::ItemKey;

use super::Collapsed;
use crate::list::{List, MountedList};

/// Pattern: Composite (widget kind) – a list whose items stand under one another: it extends [`List`] and adds the capability
/// `links` (the edges between parent and child, read from the channel `parent`) and which parents are closed (view state only
/// a tree has). Rows are drawn by the list, never by the tree.
pub trait Tree: List {
    /// Mount; the handle IS a mounted list plus the edges and the closed parents.
    fn mount_tree(&self, model: Self::Model, ctx: FlatCtx) -> Box<dyn MountedTree<Self::Model>>;
}

/// Pattern: Template Method (instance) – a mounted tree: a mounted list with edges that keeps which parents are closed and parks
/// that.
pub trait MountedTree<M>: MountedList<M> + Links {
    /// The parents the person closed.
    fn collapsed(&self) -> &Collapsed;

    /// Close the parent `key`.
    fn collapse(&self, key: &ItemKey) -> Told {
        self.collapsed().collapse(key)
    }

    /// Open the parent `key`.
    fn expand(&self, key: &ItemKey) -> Told {
        self.collapsed().expand(key)
    }

    /// Whether the row of `key` is shown: no parent above it is closed.
    fn shows(&self, key: &ItemKey) -> bool {
        !self.collapsed().hides(self.edges(), key)
    }
}

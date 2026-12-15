//! The tree as a kind of the list (H-2, package W6): the trait `Tree`, its model with the edges, its entry and the open/closed
//! state of its rows.
//!
//! Pattern: Facade – declares and re-exports. This is the NEW kind beside the old drawing of this module (`super::Tree`, the
//! APG tree view): Strangler Fig, the old views stay until the new one draws the rows by depth too. The new names are reached by
//! this path (`tree::kind::Tree`), so the old `Tree` keeps its place.

mod collapsed;
mod component;
mod model;
mod mounted;
mod tree;

pub use collapsed::Collapsed;
pub use component::TreeComponent;
pub use model::TreeModel;
pub use tree::{MountedTree, Tree};

//! What lies under the pointer.
//!
//! Pattern: Value Object – the canvas finds it once and tells the tool; a tool never searches the items itself.

use fs_components_form::capability::Edge;
use fs_components_form::component::ItemKey;

/// Pattern: Value Object – what the pointer is on, topmost first: a resize handle, an item, a connector, nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Hit {
    /// Empty space.
    Nothing,
    /// An item.
    Item(ItemKey),
    /// The resize handle (the far corner) of an item.
    Handle(ItemKey),
    /// A connector.
    Connector(Edge),
}

//! What can be selected.
//!
//! Pattern: Value Object – a closed set of the only two kinds: an item or a connector (an edge between two items).

use fs_components_form::capability::Edge;
use fs_components_form::component::ItemKey;

/// Pattern: Value Object – the selection kind: an item, or a connector (its own kind, not an item).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Target {
    /// An item.
    Item(ItemKey),
    /// A connector.
    Connector(Edge),
}

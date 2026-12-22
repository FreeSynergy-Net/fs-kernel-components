//! The model of the tree: a list plus the edges between its items.
//!
//! Pattern: Value Object + Adapter – the model HOLDS a [`ListModel`] and delegates to it (a kind with more facts extends by
//! holding); the edges come from the channel `parent` of the form `tree` (the key of the item above, none for a root).

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_form::capability::{Edge, LinkKind, Listed, Listing};
use fs_kernel_types::contract_name::CheckedName;

use crate::list::{ListModel, ListShaped, RowsRefused, item_key, model_of};

/// The relation word of an edge from a parent to its child.
const CHILD: &str = "child";

/// The kind of the edges of a tree.
pub(super) fn child_kind() -> Option<LinkKind> {
    LinkKind::parse(CHILD).ok()
}

/// Pattern: Value Object – the items of a tree in order, and an edge `parent -> child` (kind `child`) for each item whose parent
/// is known. An item whose parent is not in the data has no edge: it stands at the top.
#[derive(Clone, Debug, Default)]
pub struct TreeModel {
    list: ListModel,
    edges: Vec<Edge>,
}

impl TreeModel {
    /// A model of `list` with `edges`.
    #[must_use]
    pub fn new(list: ListModel, edges: Vec<Edge>) -> Self {
        Self { list, edges }
    }

    /// The model of `input`: the items as the list binding reads them, the edges from the channel `parent`.
    ///
    /// # Errors
    /// [`RowsRefused`] as the list binding refuses the form (a key that names no item, one key twice, a cell that is no text).
    pub fn of(input: &FormInput, ctx: &DrawCtx) -> Result<Self, RowsRefused> {
        let list = model_of(input, ctx)?;
        let edges = child_kind().map_or_else(Vec::new, |kind| {
            input
                .rows
                .iter()
                .filter_map(|row| {
                    let to = item_key(&row.key)?;
                    let from = item_key(row.get("parent")?)?;
                    list.item(&from)?;
                    Some(Edge {
                        from,
                        to,
                        kind: kind.clone(),
                    })
                })
                .collect()
        });
        Ok(Self { list, edges })
    }

    /// The edges, parent to child.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
}

impl Listed for TreeModel {
    fn listing(&self) -> Listing {
        self.list.listing().linked(self.edges.clone())
    }
}

impl ListShaped for TreeModel {
    fn list(&self) -> &ListModel {
        &self.list
    }
}

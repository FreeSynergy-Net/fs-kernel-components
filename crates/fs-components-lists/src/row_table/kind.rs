//! The trait of the row-table kind.
//!
//! Pattern: Composite (widget kind) – see [`RowTable`].

use std::sync::Arc;

use fs_components_core::flat::FlatCtx;

use super::{LayoutKeeper, RowTableView};
use crate::table::kind::{MountedTable, Table};

/// Pattern: Composite (widget kind) – the table that is ROW based like the Files program: rows with several information columns,
/// the person chooses which are shown, adds, reorders and resizes them, and a press on a head sorts (asc, desc, none, with an
/// arrow). It EXTENDS the base [`Table`] (header, rows, cells, read-only) and programs only the difference: the keeper of the
/// columns and the sort. The cell border is not drawn (style data of the kind). The sibling `grid-table` extends the same base
/// with cell edit; neither knows the other and no mode is switched: each is its own registered component.
pub trait RowTable: Table {
    /// Mount; the handle IS a mounted table plus the columns and the sort. `columns` is the keeper of THIS view, opened by the
    /// host over the description's defaults and the store of the person's choice.
    fn mount_row_table(
        &self,
        model: Self::Model,
        ctx: FlatCtx,
        columns: Arc<LayoutKeeper>,
    ) -> Box<dyn MountedRowTable<Self::Model>>;
}

/// Pattern: Template Method (instance) – a mounted row-table: a mounted table with columns and a sort.
pub trait MountedRowTable<M>: MountedTable<M> + RowTableView {}

impl<M, T: MountedTable<M> + RowTableView + ?Sized> MountedRowTable<M> for T {}

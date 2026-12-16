//! The trait of the grid-table kind.
//!
//! Pattern: Composite (widget kind) – see [`GridTable`].

use fs_components_core::flat::FlatCtx;

use crate::table::kind::{MountedTable, Table};

/// Pattern: Composite (widget kind) – the table a person walks cell by cell (the spreadsheet look). It EXTENDS the base [`Table`]
/// and programs only the difference: the cell the keyboard stands on and, later, the cell edit. It knows nothing of the row-table.
pub trait GridTable: Table {
    /// Mount; the handle IS a mounted table (the cell cursor and the edit are told through the old `grid` until they move here).
    fn mount_grid_table(
        &self,
        model: Self::Model,
        ctx: FlatCtx,
    ) -> Box<dyn MountedTable<Self::Model>>;
}

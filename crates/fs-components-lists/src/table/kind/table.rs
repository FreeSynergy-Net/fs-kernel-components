//! The trait of the table kind.
//!
//! Pattern: Composite (widget kind) – see [`Table`].

use fs_components_core::flat::FlatCtx;
use fs_components_form::capability::Told;
use fs_kernel_types::value_kind::PartName;

use super::{ColumnWidth, ColumnWidths};
use crate::list::{List, MountedList};

/// Pattern: Composite (widget kind) – a list whose parts are columns: the head names them, the person gives them widths. It
/// extends [`List`] and programs only the difference: the columns come from the form channels `columns` and `state` (the
/// binding of `rows` builds them as the parts of the model), the widths are view state only a table has and cells are drawn by
/// the primitives of the list, never by the table.
pub trait Table: List {
    /// Mount; the handle IS a mounted list plus the widths of its columns.
    fn mount_table(&self, model: Self::Model, ctx: FlatCtx) -> Box<dyn MountedTable<Self::Model>>;
}

/// Pattern: Template Method (instance) – a mounted table: a mounted list that keeps the widths of its columns and parks them.
pub trait MountedTable<M>: MountedList<M> {
    /// The widths the person gave to columns.
    fn widths(&self) -> &ColumnWidths;

    /// Tell the column showing `part` its width.
    fn widen(&self, part: &PartName, width: ColumnWidth) -> Told {
        self.widths().set(part, width)
    }
}

//! What a mounted table-like view gives: its columns and its sort.
//!
//! Pattern: Template Method (instance) – the state of a row-table; the head click goes through ONE method, so keys and mouse cannot
//! differ.

use fs_components_form::capability::{Sorts, Told};
use fs_components_form::sorting::{ColumnKey, SortProblem};

use super::LayoutKeeper;

/// Pattern: Template Method (instance) – a mounted view with columns a person chooses and heads that sort.
pub trait RowTableView: Sorts {
    /// The ONE accessor a kind writes: the person's choice of columns.
    fn columns(&self) -> &LayoutKeeper;

    /// A press on the head of `column`: its sort state goes one step on (asc, desc, none). Only a shown column has a head.
    ///
    /// # Errors
    /// [`SortProblem::UnknownColumn`] when the column is not shown here.
    fn press_head(&self, column: &ColumnKey) -> Result<Told, SortProblem> {
        if self.columns().layout().is_shown(column) {
            Ok(self.sorting().press(column))
        } else {
            Err(SortProblem::UnknownColumn(column.clone()))
        }
    }
}

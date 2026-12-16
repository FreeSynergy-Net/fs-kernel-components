//! The sort a view reports: one column, one direction.
//!
//! Pattern: Value Object – what the component tells the caller; the caller sorts (a paged or remote set is sorted by its source).

use super::{ColumnKey, SortDirection};

/// Pattern: Value Object – the column the rows are sorted by and which way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSort {
    /// The sorted column.
    pub column: ColumnKey,
    /// The way it runs.
    pub direction: SortDirection,
}

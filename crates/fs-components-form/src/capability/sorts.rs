//! Sorting by a column head.
//!
//! Pattern: Mixin over a State object – what is sorted lives in [`Sorting`]; the component reports it and never sorts rows (a
//! paged or remote set is sorted by its source, the caller). Not [`Orders`](super::Orders): that MOVES items by hand, this ORDERS
//! them by a column.

use crate::component::Mounted;
use crate::sorting::{ColumnKey, ColumnSort, SortState, Sorting};

/// Pattern: Mixin over a State object – a mounted view whose column heads sort.
pub trait Sorts: Mounted {
    /// The ONE accessor a component writes.
    fn sorting(&self) -> &Sorting;

    /// The sort to report to the caller.
    fn sorted_by(&self) -> Option<ColumnSort> {
        self.sorting().current()
    }

    /// The arrow of this column.
    fn state_of(&self, column: &ColumnKey) -> SortState {
        self.sorting().state_of(column)
    }
}

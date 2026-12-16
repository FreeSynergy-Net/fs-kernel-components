//! The sort state a table-like view keeps.
//!
//! Pattern: State – which column is sorted and which way; told by a press on a head, asked by the head for its arrow. ONE sorted
//! column at a time (a second level, the shift press of the old `list_view`, is a card).

use std::sync::Mutex;

use super::{ColumnKey, ColumnSort, SortState};
use crate::capability::{Told, done, lock};

/// Pattern: State – the one sorted column of a view, or none.
#[derive(Debug, Default)]
pub struct Sorting {
    held: Mutex<Option<ColumnSort>>,
}

impl Sorting {
    /// Nothing sorted.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The sort now, if any: what the component reports to the caller.
    #[must_use]
    pub fn current(&self) -> Option<ColumnSort> {
        lock(&self.held).clone()
    }

    /// The state of this column, for its arrow.
    #[must_use]
    pub fn state_of(&self, column: &ColumnKey) -> SortState {
        lock(&self.held)
            .as_ref()
            .filter(|sort| &sort.column == column)
            .map_or(SortState::Unsorted, |sort| {
                SortState::Sorted(sort.direction)
            })
    }

    /// A press on the head of `column`: its state goes one step on ([`SortState::next`]); another column that was sorted
    /// is unsorted by it (one sorted column at a time). Whether the column exists is the view's to ask first.
    pub fn press(&self, column: &ColumnKey) -> Told {
        let next = self.state_of(column).next();
        *lock(&self.held) = next.direction().map(|direction| ColumnSort {
            column: column.clone(),
            direction,
        });
        done(true)
    }

    /// Sort as told (a stored view, a reset); `None` = unsorted.
    pub fn set(&self, sort: Option<ColumnSort>) -> Told {
        let mut held = lock(&self.held);
        let changed = *held != sort;
        *held = sort;
        done(changed)
    }
}

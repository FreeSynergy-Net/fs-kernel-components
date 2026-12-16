//! The sort state of one column and its cycle.
//!
//! Pattern: State (cycle) – three states, asc -> desc -> none -> asc; `next` is the only transition, so the head click and the
//! keyboard cannot differ.

use super::{SortDirection, SortProblem};

/// Pattern: State – whether a column is sorted and which way. The words are the wire/stored forms (an edge of the system).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortState {
    /// Not sorted by this column.
    #[default]
    Unsorted,
    /// Sorted by this column, this way.
    Sorted(SortDirection),
}

impl SortState {
    /// What a press on the head of this column makes of it: ascending, then descending, then none, then ascending again.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Unsorted => Self::Sorted(SortDirection::Ascending),
            Self::Sorted(SortDirection::Ascending) => Self::Sorted(SortDirection::Descending),
            Self::Sorted(SortDirection::Descending) => Self::Unsorted,
        }
    }

    /// The direction, if sorted.
    #[must_use]
    pub fn direction(self) -> Option<SortDirection> {
        match self {
            Self::Unsorted => None,
            Self::Sorted(direction) => Some(direction),
        }
    }

    /// The word of this state for a wire or a store.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Unsorted => "none",
            Self::Sorted(SortDirection::Ascending) => "ascending",
            Self::Sorted(SortDirection::Descending) => "descending",
        }
    }

    /// The state a word names.
    ///
    /// # Errors
    /// [`SortProblem::UnknownState`] for any other word.
    pub fn parse(word: &str) -> Result<Self, SortProblem> {
        [
            Self::Unsorted,
            Self::Sorted(SortDirection::Ascending),
            Self::Sorted(SortDirection::Descending),
        ]
        .into_iter()
        .find(|state| state.word() == word)
        .ok_or_else(|| SortProblem::UnknownState(word.to_owned()))
    }
}

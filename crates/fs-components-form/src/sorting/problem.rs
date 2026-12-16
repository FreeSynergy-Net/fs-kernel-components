//! Why a sort text or a sort press is refused.
//!
//! Pattern: Value Object – a closed set of the faults of sorting, found once at the edge (parse, don't validate).

use std::fmt;

use super::ColumnKey;

/// Pattern: Value Object – what is wrong with a sort asked for. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortProblem {
    /// A stored or sent sort word is none of `none`, `ascending`, `descending`.
    UnknownState(String),
    /// The view has no column with this key (a head that is not there cannot be pressed).
    UnknownColumn(ColumnKey),
}

impl fmt::Display for SortProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownState(word) => write!(f, "`{word}` is not a sort state"),
            Self::UnknownColumn(key) => write!(f, "there is no column `{key}` to sort by"),
        }
    }
}

impl std::error::Error for SortProblem {}

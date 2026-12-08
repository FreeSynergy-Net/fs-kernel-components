//! The identity of one item of a set.
//!
//! Pattern: Value Object – a closed set of the only two things an item can be.

use fs_types::{BasicValue, Choice, Reference};

/// Pattern: Value Object – a record (its AS2 `id`) or a word of a choice list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ItemKey {
    /// A record.
    Record(Reference),
    /// A word of a choice list.
    Choice(Choice),
}

impl ItemKey {
    /// The text, for the wire only.
    #[must_use]
    pub fn as_text(&self) -> String {
        match self {
            Self::Record(record) => record.canonical(),
            Self::Choice(word) => word.as_str().to_owned(),
        }
    }
}

//! The key of a column.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) – a column IS the part of the value it shows, so its key is the
//! checked [`PartName`] of that part (the word rule is the part's, never a second one); parsed once at the edge.

use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::PartName;

/// Pattern: Value Object – the key of one column (`name`, `modified`): what the layout, the sort and the store go by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColumnKey(PartName);

impl ColumnKey {
    /// The key of the column showing `part`.
    #[must_use]
    pub fn of(part: PartName) -> Self {
        Self(part)
    }

    /// The part this column shows.
    #[must_use]
    pub fn part(&self) -> &PartName {
        &self.0
    }
}

impl CheckedName for ColumnKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        PartName::parse(text).map(Self)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<PartName> for ColumnKey {
    fn from(part: PartName) -> Self {
        Self(part)
    }
}

impl fmt::Display for ColumnKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

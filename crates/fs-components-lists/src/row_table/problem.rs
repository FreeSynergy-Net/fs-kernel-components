//! Why a choice of columns or a store is refused.
//!
//! Pattern: Value Object – closed sets of faults, found once at the edge (parse, don't validate); a refusal says what it is, so
//! the person can be told.

use std::fmt;

use fs_components_form::sorting::ColumnKey;

/// Pattern: Value Object – what is wrong with a layout or a change of it. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutProblem {
    /// The description names no column.
    NoColumns,
    /// Two columns carry this key; a key names ONE column.
    DuplicateKey(ColumnKey),
    /// The description shows no column at all.
    NothingShown,
    /// The view has no column with this key.
    UnknownColumn(ColumnKey),
    /// The description keeps this column shown (the name of a thing).
    KeptShown(ColumnKey),
    /// This is the last column shown; one stays.
    LastShown(ColumnKey),
    /// The least width is above the most.
    BadLimits,
    /// The limits file is not valid.
    BadData(String),
    /// The change was made but the store did not keep it.
    NotKept(StoreProblem),
}

impl fmt::Display for LayoutProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoColumns => f.write_str("the view has no columns"),
            Self::DuplicateKey(key) => write!(f, "two columns have the key `{key}`"),
            Self::NothingShown => f.write_str("no column is shown by default"),
            Self::UnknownColumn(key) => write!(f, "there is no column `{key}`"),
            Self::KeptShown(key) => write!(f, "the column `{key}` cannot be hidden"),
            Self::LastShown(key) => write!(f, "`{key}` is the last column shown"),
            Self::BadLimits => f.write_str("the least width is above the most"),
            Self::BadData(why) => write!(f, "the column limits are not valid: {why}"),
            Self::NotKept(why) => write!(f, "the choice was not kept: {why}"),
        }
    }
}

impl std::error::Error for LayoutProblem {}

/// Pattern: Value Object – a store could not keep a layout. The reason is the store's own words (an edge: a file, a setting).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreProblem(pub String);

impl fmt::Display for StoreProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StoreProblem {}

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

impl LayoutProblem {
    /// The name of the text object that says this to the person.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoColumns => "row-table.layout-no-columns",
            Self::DuplicateKey(_) => "row-table.layout-duplicate-column",
            Self::NothingShown => "row-table.layout-nothing-shown",
            Self::UnknownColumn(_) => "row-table.layout-unknown-column",
            Self::KeptShown(_) => "row-table.layout-column-kept",
            Self::LastShown(_) => "row-table.layout-last-column",
            Self::BadLimits => "row-table.layout-bad-limits",
            Self::BadData(_) => "row-table.layout-bad-data",
            Self::NotKept(_) => "row-table.layout-not-kept",
        }
    }
}

impl std::error::Error for LayoutProblem {}

/// Pattern: Value Object – why a store could not give or keep a layout. A closed set; the detail is the store's own words (an edge: a
/// file, a setting) and is never shown to the person: the person reads the text named by [`StoreProblem::code`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreProblem {
    /// The store only reads (a migration source): new writes go to another store.
    ReadOnly,
    /// Something is kept and could not be read.
    Unreadable(String),
    /// A layout could not be written.
    NotWritten(String),
}

impl StoreProblem {
    /// The name of the text object that says this to the person.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::ReadOnly => "row-table.store-read-only",
            Self::Unreadable(_) => "row-table.store-unreadable",
            Self::NotWritten(_) => "row-table.store-not-written",
        }
    }
}

impl fmt::Display for StoreProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly => f.write_str("read-only store"),
            Self::Unreadable(why) => write!(f, "unreadable: {why}"),
            Self::NotWritten(why) => write!(f, "not written: {why}"),
        }
    }
}

impl std::error::Error for StoreProblem {}

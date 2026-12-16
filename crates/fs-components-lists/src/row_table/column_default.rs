//! What the description says about one column.
//!
//! Pattern: Value Object (+ fluent Builder) – one column of the description: its key, whether it starts shown, whether it must
//! stay shown, its first width. Titles are text objects of the description, not here.

use fs_components_form::sorting::ColumnKey;

use crate::table::kind::ColumnWidth;

/// Pattern: Value Object – a column as the description gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnDefault {
    pub(super) key: ColumnKey,
    pub(super) shown: bool,
    pub(super) kept: bool,
    pub(super) width: Option<ColumnWidth>,
}

impl ColumnDefault {
    /// A column shown at first, hideable, as wide as the kind says.
    #[must_use]
    pub fn new(key: ColumnKey) -> Self {
        Self {
            key,
            shown: true,
            kept: false,
            width: None,
        }
    }

    /// Not shown at first (the person can add it).
    #[must_use]
    pub fn hidden(mut self) -> Self {
        self.shown = false;
        self
    }

    /// Always shown (the name of a thing); also shown at first.
    #[must_use]
    pub fn kept_shown(mut self) -> Self {
        self.kept = true;
        self.shown = true;
        self
    }

    /// Its first width.
    #[must_use]
    pub fn width(mut self, width: ColumnWidth) -> Self {
        self.width = Some(width);
        self
    }

    /// The key.
    #[must_use]
    pub fn key(&self) -> &ColumnKey {
        &self.key
    }
}

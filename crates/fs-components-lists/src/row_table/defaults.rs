//! The columns of the description, checked.
//!
//! Pattern: Value Object (parse, don't validate) – the columns a description gives are checked ONCE: at least one, unique keys,
//! at least one shown; every later object may rely on it.

use std::collections::BTreeSet;

use super::{ColumnDefault, LayoutProblem};

/// Pattern: Value Object – the checked columns of a view, in the description's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnDefaults(Vec<ColumnDefault>);

impl ColumnDefaults {
    /// Check the columns of a description.
    ///
    /// # Errors
    /// [`LayoutProblem::NoColumns`], [`LayoutProblem::DuplicateKey`] or [`LayoutProblem::NothingShown`].
    pub fn new(columns: Vec<ColumnDefault>) -> Result<Self, LayoutProblem> {
        if columns.is_empty() {
            return Err(LayoutProblem::NoColumns);
        }
        let mut seen = BTreeSet::new();
        for column in &columns {
            if !seen.insert(column.key.clone()) {
                return Err(LayoutProblem::DuplicateKey(column.key.clone()));
            }
        }
        if !columns.iter().any(|c| c.shown) {
            return Err(LayoutProblem::NothingShown);
        }
        Ok(Self(columns))
    }

    /// The columns, in the description's order.
    #[must_use]
    pub fn columns(&self) -> &[ColumnDefault] {
        &self.0
    }

    /// The column with this key.
    #[must_use]
    pub fn get(&self, key: &fs_components_form::sorting::ColumnKey) -> Option<&ColumnDefault> {
        self.0.iter().find(|c| &c.key == key)
    }
}

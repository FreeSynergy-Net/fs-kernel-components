//! A fake row-table handle and sample columns, for the kit and for tests of hosts.
//!
//! Pattern: Fake (test double) – the smallest implementor of [`RowTableView`]: no drawing, no rows; it keeps the columns and the
//! sort exactly as a real kind must. A real kind runs the same kit rows over its own handle.

use std::sync::Arc;

use fs_components_form::capability::Sorts;
use fs_components_form::component::Mounted;
use fs_components_form::sorting::{ColumnKey, Sorting};
use fs_components_form::view_choice::ViewName;
use fs_kernel_types::contract_name::CheckedName;

use super::{ColumnDefault, ColumnDefaults, ColumnStore, LayoutKeeper, RowTableView, WidthLimits};
use crate::table::kind::ColumnWidth;

/// A column key of the samples.
///
/// # Panics
/// Never for the sample words.
#[must_use]
pub fn key(word: &str) -> ColumnKey {
    ColumnKey::parse(word).expect("a sample column word")
}

/// The columns of a Files-like description: `name` (kept), `size`, `modified`, `kind` (not shown at first).
///
/// # Panics
/// Never: the sample is valid.
#[must_use]
pub fn sample_defaults() -> ColumnDefaults {
    let wide = ColumnWidth::of(220).expect("not zero");
    ColumnDefaults::new(vec![
        ColumnDefault::new(key("name")).kept_shown().width(wide),
        ColumnDefault::new(key("size")),
        ColumnDefault::new(key("modified")),
        ColumnDefault::new(key("kind")).hidden(),
    ])
    .expect("the sample columns are valid")
}

/// The view of the samples.
///
/// # Panics
/// Never for the sample word.
#[must_use]
pub fn sample_view() -> ViewName {
    ViewName::parse("files-list").expect("a sample view word")
}

/// A mounted row-table with nothing to draw.
pub struct FakeRowTable {
    columns: Arc<LayoutKeeper>,
    sorting: Sorting,
}

impl FakeRowTable {
    /// A fake over the sample columns, its choice kept in `store`.
    #[must_use]
    pub fn over(store: Arc<dyn ColumnStore>) -> Self {
        let keeper = LayoutKeeper::open(
            sample_view(),
            sample_defaults(),
            WidthLimits::standard(),
            store,
        );
        Self {
            columns: Arc::new(keeper),
            sorting: Sorting::new(),
        }
    }
}

impl Mounted for FakeRowTable {}

impl Sorts for FakeRowTable {
    fn sorting(&self) -> &Sorting {
        &self.sorting
    }
}

impl RowTableView for FakeRowTable {
    fn columns(&self) -> &LayoutKeeper {
        &self.columns
    }
}

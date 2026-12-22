//! The layouts the old `list_view` kept in files, read for the row-table, and the store that moves them on.
//!
//! Pattern: Adapter (Strangler Fig) + Composite – [`LegacyColumnSource`] is a READ-ONLY migration source over the old file store: it reads
//! what the Files program kept (same words) and REPORTS a file it cannot read; it never writes (storage rule: no component kind writes
//! layout files). [`MigratingStore`] puts a store that takes writes in front of it: a layout is read from the new store first, from the
//! old files when the new one has none, and every save goes to the new store. The settings-profile store of C1 is the later new store.

use std::path::Path;
use std::sync::Arc;

use fs_components_form::view_choice::ViewName;
use fs_kernel_types::contract_name::CheckedName;

use super::{ColumnStore, StoreProblem, StoredLayout};
use crate::list_view::FileStore;

/// Pattern: Adapter – the old file store as a read-only [`ColumnStore`].
#[derive(Clone, Debug)]
pub struct LegacyColumnSource {
    old: FileStore,
}

impl LegacyColumnSource {
    /// Old layout files in this folder.
    #[must_use]
    pub fn in_dir(dir: impl AsRef<Path>) -> Self {
        Self {
            old: FileStore::new(dir),
        }
    }
}

impl ColumnStore for LegacyColumnSource {
    fn load(&self, view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem> {
        self.old
            .try_load(view.as_str())
            .map(|text| text.map(StoredLayout::from_text))
            .map_err(|e| StoreProblem::Unreadable(e.to_string()))
    }

    fn save(&self, _view: &ViewName, _layout: &StoredLayout) -> Result<(), StoreProblem> {
        Err(StoreProblem::ReadOnly)
    }
}

/// Pattern: Composite – a store that takes writes, with an old store behind it that is only read.
pub struct MigratingStore {
    fresh: Arc<dyn ColumnStore>,
    old: Arc<dyn ColumnStore>,
}

impl MigratingStore {
    /// Writes go to `fresh`; a view `fresh` has nothing for is read from `old`.
    #[must_use]
    pub fn new(fresh: Arc<dyn ColumnStore>, old: Arc<dyn ColumnStore>) -> Self {
        Self { fresh, old }
    }
}

impl ColumnStore for MigratingStore {
    fn load(&self, view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem> {
        match self.fresh.load(view)? {
            Some(layout) => Ok(Some(layout)),
            None => self.old.load(view),
        }
    }

    fn save(&self, view: &ViewName, layout: &StoredLayout) -> Result<(), StoreProblem> {
        self.fresh.save(view, layout)
    }
}

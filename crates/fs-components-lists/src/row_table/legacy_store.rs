//! The column store kind that keeps files: the port of the old `list_view` store.
//!
//! Pattern: Adapter (Strangler Fig) – the old [`LayoutStore`] (one text file per view, `FileStore`) behind the new [`ColumnStore`]; the old
//! store and its files stay as they are, so a layout kept by the Files program reads in a row-table (same words). ONE kind: the
//! settings-profile store of C1 is another kind, later.

use std::path::Path;
use std::sync::Arc;

use fs_components_form::view_choice::ViewName;
use fs_types::contract_name::CheckedName;

use super::{ColumnStore, StoreProblem, StoredLayout};
use crate::list_view::{FileStore, LayoutStore};

/// Pattern: Adapter – an old [`LayoutStore`] as a [`ColumnStore`].
#[derive(Clone)]
pub struct FileColumnStore {
    old: Arc<dyn LayoutStore>,
}

impl FileColumnStore {
    /// Files in this folder (the old `FileStore`).
    #[must_use]
    pub fn in_dir(dir: impl AsRef<Path>) -> Self {
        Self::over(Arc::new(FileStore::new(dir)))
    }

    /// Any old store.
    #[must_use]
    pub fn over(old: Arc<dyn LayoutStore>) -> Self {
        Self { old }
    }
}

impl ColumnStore for FileColumnStore {
    fn load(&self, view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem> {
        Ok(self.old.load(view.as_str()).map(StoredLayout::from_text))
    }

    fn save(&self, view: &ViewName, layout: &StoredLayout) -> Result<(), StoreProblem> {
        // the old store answers nothing: an unwritable folder is not seen here (the old behaviour; a card for a typed answer)
        self.old.save(view.as_str(), layout.as_text());
        Ok(())
    }
}

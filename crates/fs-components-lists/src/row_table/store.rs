//! Where the choice of columns is kept, per view.
//!
//! Pattern: Strategy (`ColumnStore`) – keyed by the view (never a position, ADR 0069). The component knows no file path and no
//! format. Kinds: `MemoryStore` (this run), `NoStore` (nothing kept), the file store of the old `list_view` (an adapter,
//! part 2) and the settings-profile store C1 provides (a later kind).

use std::collections::BTreeMap;
use std::sync::Mutex;

use fs_components_form::view_choice::ViewName;

use super::{StoreProblem, StoredLayout};

/// Pattern: Strategy – keeps and gives back the layout of a view.
pub trait ColumnStore: Send + Sync {
    /// What is kept for this view: `Ok(None)` = nothing kept yet.
    ///
    /// # Errors
    /// [`StoreProblem`] when something is kept and could not be read (never a silent fallback).
    fn load(&self, view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem>;

    /// Keep this for this view.
    ///
    /// # Errors
    /// [`StoreProblem`] when it could not be kept.
    fn save(&self, view: &ViewName, layout: &StoredLayout) -> Result<(), StoreProblem>;
}

/// Pattern: Null Object – keeps nothing; the choice is gone at the restart.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoStore;

impl ColumnStore for NoStore {
    fn load(&self, _view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem> {
        Ok(None)
    }

    fn save(&self, _view: &ViewName, _layout: &StoredLayout) -> Result<(), StoreProblem> {
        Ok(())
    }
}

/// Pattern: Strategy (kind) – keeps the layouts for the run of the program.
#[derive(Debug, Default)]
pub struct MemoryStore(Mutex<BTreeMap<ViewName, StoredLayout>>);

impl ColumnStore for MemoryStore {
    fn load(&self, view: &ViewName) -> Result<Option<StoredLayout>, StoreProblem> {
        let kept = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(kept.get(view).cloned())
    }

    fn save(&self, view: &ViewName, layout: &StoredLayout) -> Result<(), StoreProblem> {
        let mut kept = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        kept.insert(view.clone(), layout.clone());
        Ok(())
    }
}

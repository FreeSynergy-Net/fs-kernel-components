//! The layout of one view, kept as it changes.
//!
//! Pattern: State + Observer of a Strategy – tells the layout what the person decided and tells the [`ColumnStore`] to keep it;
//! the view asks the keeper, never the store, and the store knows no layout.

use std::sync::{Arc, Mutex};

use fs_components_form::capability::Done;
use fs_components_form::sorting::ColumnKey;
use fs_components_form::view_choice::ViewName;

use super::{
    ColumnDefaults, ColumnLayout, ColumnStore, LayoutProblem, Place, StoreProblem, WidthLimits,
};
use crate::table::kind::ColumnWidth;

/// Pattern: State + Observer – the person's choice of columns for ONE view, kept in a store.
pub struct LayoutKeeper {
    view: ViewName,
    layout: Mutex<ColumnLayout>,
    store: Arc<dyn ColumnStore>,
    /// What could not be read at `open`, until it was said once.
    not_read: Mutex<Option<StoreProblem>>,
}

impl LayoutKeeper {
    /// The layout of `view`: the description's, changed by what the store kept.
    #[must_use]
    pub fn open(
        view: ViewName,
        defaults: ColumnDefaults,
        limits: WidthLimits,
        store: Arc<dyn ColumnStore>,
    ) -> Self {
        let fresh = ColumnLayout::new(defaults, limits);
        let (layout, not_read) = match store.load(&view) {
            Ok(Some(stored)) => (fresh.with_stored(&stored), None),
            Ok(None) => (fresh, None),
            Err(problem) => (fresh, Some(problem)),
        };
        Self {
            view,
            layout: Mutex::new(layout),
            store,
            not_read: Mutex::new(not_read),
        }
    }

    /// Why the person's layout could not be read, ONCE (the view says it then; the default layout is shown meanwhile). Later: `None`.
    pub fn take_not_read(&self) -> Option<StoreProblem> {
        self.not_read
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
    }

    /// The view this keeper is for.
    #[must_use]
    pub fn view(&self) -> &ViewName {
        &self.view
    }

    /// The layout now (a copy: the view draws from it).
    #[must_use]
    pub fn layout(&self) -> ColumnLayout {
        self.layout
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Tell the layout `change`; keep it when something changed.
    fn tell(
        &self,
        change: impl FnOnce(&mut ColumnLayout) -> Result<Done, LayoutProblem>,
    ) -> Result<Done, LayoutProblem> {
        let mut layout = self
            .layout
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let done = change(&mut layout)?;
        if done == Done::Changed {
            self.store
                .save(&self.view, &layout.to_stored())
                .map_err(LayoutProblem::NotKept)?;
        }
        Ok(done)
    }

    /// Add a column.
    ///
    /// # Errors
    /// What [`ColumnLayout::show`] refuses, or `NotKept`.
    pub fn show(&self, key: &ColumnKey) -> Result<Done, LayoutProblem> {
        self.tell(|l| l.show(key))
    }

    /// Hide a column.
    ///
    /// # Errors
    /// What [`ColumnLayout::hide`] refuses, or `NotKept`.
    pub fn hide(&self, key: &ColumnKey) -> Result<Done, LayoutProblem> {
        self.tell(|l| l.hide(key))
    }

    /// Move a column.
    ///
    /// # Errors
    /// What [`ColumnLayout::move_to`] refuses, or `NotKept`.
    pub fn move_to(&self, key: &ColumnKey, place: &Place) -> Result<Done, LayoutProblem> {
        self.tell(|l| l.move_to(key, place))
    }

    /// Widen or narrow a column; the width it has now is returned.
    ///
    /// # Errors
    /// `UnknownColumn`, or `NotKept`.
    pub fn resize(
        &self,
        key: &ColumnKey,
        width: ColumnWidth,
    ) -> Result<ColumnWidth, LayoutProblem> {
        let mut held = width;
        self.tell(|l| {
            held = l.resize(key, width)?;
            Ok(Done::Changed)
        })?;
        Ok(held)
    }

    /// Back to the description's layout.
    ///
    /// # Errors
    /// `NotKept`.
    pub fn reset(&self) -> Result<Done, LayoutProblem> {
        self.tell(|l| {
            let was = l.clone();
            l.reset();
            Ok(if was == *l {
                Done::Unchanged
            } else {
                Done::Changed
            })
        })
    }
}

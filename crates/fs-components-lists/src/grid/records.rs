//! The rows of a grid as records: the two words `activate` and `menu` of the one row table ([`RowCommands`]).
//!
//! Pattern: Adapter (cell clicks and keys of the grid in, [`RowCommands`] of the row out; the grid keeps no choice of its own).

use std::sync::Arc;

use fs_components_core::row_commands::{RowCommands, RowEvents, is_open};

use super::view::Grid;
use crate::keys::is_menu;
use fs_components_form::key::{Handled, KeyEvent};

impl Grid {
    /// The rows are records: click, Enter and Space tell `activate`, a right click, Shift+F10 and the Menu key tell `menu`, and the
    /// row the owner says is chosen is marked.
    #[must_use]
    pub fn rows_of(mut self, events: Arc<dyn RowEvents>) -> Self {
        self.records = Some(events);
        self
    }

    fn commands(&self, row: &str) -> Option<RowCommands> {
        let events = self.records.clone()?;
        Some(RowCommands::new(
            format!("{}-row-{row}", self.id),
            row,
            events,
        ))
    }

    pub(super) fn activate_record(&self, row: &str) {
        if let Some(commands) = self.commands(row) {
            let _ = commands.activate();
            self.live.refresh_now();
        }
    }

    /// A left click on a cell of the row: `activate`, or `open` for the second click of a double click on the same row.
    pub(super) fn click_record(&self, row: &str) {
        if let Some(commands) = self.commands(row) {
            let _ = commands.click();
            self.live.refresh_now();
        }
    }

    /// The key of `open` (Ctrl+Enter): `open` of the row the cursor is on.
    pub(super) fn open_key(&self, event: &KeyEvent) -> Handled {
        if !is_open(event) {
            return false;
        }
        let Some(commands) = self.cursor().and_then(|(row, _)| self.commands(&row)) else {
            return false;
        };
        let _ = commands.open();
        self.live.refresh_now();
        true
    }

    /// The right button on a cell: the cursor goes there and the menu of its row opens at the pointer.
    pub(super) fn menu_on(&self, row: &str, col: &str, at: (f32, f32)) {
        if let Some(commands) = self.commands(row) {
            self.go_to(row, col);
            let _ = commands.menu_at(at);
            self.live.refresh_now();
        }
    }

    /// The Menu key or Shift+F10: the menu of the row the cursor is on.
    pub(super) fn menu_key(&self, event: &KeyEvent) -> Handled {
        if !is_menu(event) {
            return false;
        }
        let Some(commands) = self.cursor().and_then(|(row, _)| self.commands(&row)) else {
            return false;
        };
        let _ = commands.menu_at(commands.anchor());
        self.live.refresh_now();
        true
    }

    pub(super) fn is_chosen(&self, row: &str) -> bool {
        self.records.as_ref().is_some_and(|r| r.is_chosen(row))
    }
}

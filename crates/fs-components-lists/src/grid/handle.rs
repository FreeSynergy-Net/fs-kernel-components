//! What the program asks of a grid and tells it: the cursor, the cell the keys are in, the open rows.
//!
//! Pattern: Facade — the calls of the program on the handle `Grid`, apart from building it and from the person's input (`view.rs`).

use std::collections::HashMap;
use std::sync::Arc;

use super::model::State;
use super::view::Grid;

impl Grid {
    /// This grid, made from new data, in the place of `old`, which may still be on screen: from here on the two are ONE grid
    /// (one state, one live area), so what is drawn and its handlers show the new rows and columns. The cursor stays on its
    /// cell and a parent stays open or closed when it is still there; the grid still knows that it has the keyboard.
    /// The handle of `old` stays usable, but what it builds uses its OLD marks and column widths until the next build of the
    /// returned grid.
    #[must_use]
    pub fn in_place_of(mut self, old: &Grid) -> Self {
        if Arc::ptr_eq(&self.state, &old.state) {
            return self;
        }
        let cursor = old.cursor();
        {
            let (mut fresh, held) = (self.slot(), old.slot());
            fresh.keep_of(&held);
        }
        if let Some((row, col)) = cursor {
            self.go_to(&row, &col);
        }
        std::mem::swap(&mut *old.slot(), &mut *self.slot());
        self.state = Arc::clone(&old.state);
        self.live = old.live;
        self
    }

    /// The id of the cell of a row and a column (`<id>-cell-<row>-<column>`; a spanning cell has the id of the first column).
    pub fn cell_id(&self, row: &str, col: &str) -> String {
        format!("{}-cell-{row}-{col}", self.id)
    }

    /// Whether the keys are inside a cell.
    pub fn inside(&self) -> bool {
        self.slot().inside()
    }

    /// The keys come back out of the cell: what the content calls when it gets Escape (it has the keyboard, not the grid).
    pub fn leave_cell(&self) {
        let told = {
            let mut state = self.slot();
            let at = Self::cursor_of(&state);
            state.leave().then_some(at).flatten()
        };
        self.live.refresh_now();
        if let (Some((row, col)), Some(handler)) = (told, &self.on_leave) {
            handler(&row, &col);
        }
    }

    fn cursor_of(state: &State) -> Option<(String, String)> {
        let (row, col) = state.cursor();
        let at = state.shown().get(row)?.node;
        Some((state.key_of(at).to_owned(), state.col_key(col).to_owned()))
    }

    /// How many columns the grid has.
    pub fn column_count(&self) -> usize {
        self.slot().cols().len()
    }

    /// The cell the cursor is on: the key of its row and of its column.
    pub fn cursor(&self) -> Option<(String, String)> {
        let state = self.slot();
        let (row, col) = state.cursor();
        let shown = state.shown();
        let at = shown.get(row)?;
        Some((
            state.key_of(at.node).to_owned(),
            state.col_key(col).to_owned(),
        ))
    }

    /// Put the cursor on the cell with these keys (a row and a column); false when it is not there (or not shown).
    pub fn go_to(&self, row: &str, col: &str) -> bool {
        let mut state = self.slot();
        let Some(node) = state.find(row) else {
            return false;
        };
        let at = (0..state.cols().len()).find(|&i| state.col_key(i) == col);
        at.is_some_and(|c| state.go(node, c))
    }

    /// Whether the row with this key is open (a treegrid parent).
    pub fn is_open(&self, key: &str) -> bool {
        let state = self.slot();
        state.find(key).is_some_and(|n| state.is_open(n))
    }

    /// Open or close the row with this key from the program.
    pub fn set_open(&self, key: &str, open: bool) {
        let changed = {
            let mut state = self.slot();
            state.find(key).is_some_and(|n| state.set_open(n, open))
        };
        if changed {
            self.live.refresh_now();
        }
    }
}

impl State {
    /// Take over what the reader and the window made of `old`: the open marks of the parents still there and whether the
    /// grid has the keyboard (the cursor goes over by its keys, after this).
    fn keep_of(&mut self, old: &State) {
        self.focused = old.focused;
        // Only a parent has an open mark; a flat grid has none, and this runs on every draw.
        if self.nodes.iter().all(|n| n.children.is_empty()) {
            return;
        }
        // The first node of a key wins, hence from the back.
        let open: HashMap<&str, bool> = old
            .nodes
            .iter()
            .rev()
            .map(|n| (n.key.as_str(), n.open))
            .collect();
        for node in self.nodes.iter_mut().filter(|n| !n.children.is_empty()) {
            if let Some(was) = open.get(node.key.as_str()) {
                node.open = *was;
            }
        }
    }
}

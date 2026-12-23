//! The table of a row: click, Enter, right click, Shift+F10 and the Menu key to the two words.
//!
//! Pattern: Adapter (see `mod.rs`).

use std::sync::Arc;

use super::{ClickInterval, Outcome, RowEvents};
use super::{DoubleClick, is_open};
use crate::keys::is_menu;
use fs_components_form::form_write::trigger::{ACTIVATE, MENU, OPEN};
use fs_components_form::key::{Key, KeyEvent};
use fs_kernel_decision::Refusal;

/// The two words of one row. Cheap to clone.
#[derive(Clone)]
pub struct RowCommands {
    id: String,
    key: String,
    locked: Option<Refusal>,
    events: Arc<dyn RowEvents>,
    clicks: DoubleClick,
}

impl RowCommands {
    /// The commands of the row `key` whose element has the id `id` (the menu of a key hangs under it).
    pub fn new(id: impl Into<String>, key: impl Into<String>, events: Arc<dyn RowEvents>) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            locked: None,
            events,
            clicks: DoubleClick::shared(),
        }
    }

    /// The row is locked: nothing is sent, the reason is said.
    #[must_use]
    pub fn locked(mut self, reason: Option<Refusal>) -> Self {
        self.locked = reason;
        self
    }

    /// The interval of a double click on this row (a person's setting); the default is the data file of the crate.
    #[must_use]
    pub fn with_double_click(mut self, within: ClickInterval) -> Self {
        self.clicks = self.clicks.within(within);
        self
    }

    /// The whole counter of double clicks (its clock, interval and memory): what a test sets, and what views share when they must
    /// not lose the last click.
    #[must_use]
    pub fn with_clicks(mut self, clicks: DoubleClick) -> Self {
        self.clicks = clicks;
        self
    }

    /// A left click on the row: the first click of a double click is `activate` at once (nothing waits); the second click on the same
    /// row within the interval is `open` and not `activate` again.
    pub fn click(&self) -> Outcome {
        if self.second_click() {
            self.open()
        } else {
            self.activate()
        }
    }

    /// Count a click on this row: whether it is the second click of a double click. For a view that does more with a click than
    /// tell `activate` (a tree opens its node): it tells [`RowCommands::open`] for a second click and goes on as before otherwise.
    pub fn second_click(&self) -> bool {
        self.clicks.click(&self.id)
    }

    /// The trigger `open`: a double click on the row, or Ctrl+Enter. A place without an `[[action]]` for it does nothing.
    pub fn open(&self) -> Outcome {
        self.send(
            OPEN,
            |events, key| events.open_from(key, &self.id),
            Outcome::Opened,
        )
    }

    /// The trigger `activate`: a click on the row, or Enter.
    pub fn activate(&self) -> Outcome {
        self.send(
            ACTIVATE,
            |events, key| events.activate_from(key, &self.id),
            Outcome::Activated,
        )
    }

    /// The trigger `menu` at `at` (window coordinates): a right click puts it at the pointer.
    pub fn menu_at(&self, at: (f32, f32)) -> Outcome {
        self.send(
            MENU,
            |events, key| events.menu_from(key, &self.id, at),
            Outcome::Menu,
        )
    }

    /// A key on the row: Enter = `activate`; Ctrl+Enter (the shared key of `open`) = `open`; the Menu key and Shift+F10 = `menu` at [`RowCommands::anchor`]. `Outcome::Nothing` = not
    /// the row's (Space, arrows and the rest stay with the owner).
    pub fn key_press(&self, event: &KeyEvent) -> Outcome {
        if is_open(event) {
            return self.open();
        }
        if event.ctrl || event.alt {
            return Outcome::Nothing;
        }
        if event.key == Key::Enter {
            self.activate()
        } else if is_menu(event) {
            self.menu_at(self.anchor())
        } else {
            Outcome::Nothing
        }
    }

    /// Where a menu opened by a key hangs: under the left edge of the row, from its measured place; `(0, 0)` while it is not laid
    /// out.
    pub fn anchor(&self) -> (f32, f32) {
        blinc_layout::selector::query(&self.id)
            .and_then(|q| q.bounds())
            .map_or((0.0, 0.0), |b| below(b.x, b.y, b.height))
    }

    fn send(
        &self,
        trigger: &str,
        call: impl FnOnce(&dyn RowEvents, &str) -> Result<(), Refusal>,
        done: Outcome,
    ) -> Outcome {
        self.events.choose(&self.key);
        let checked = match &self.locked {
            Some(reason) => Err(reason.clone()),
            None => self.events.allowed(trigger, &self.key),
        };
        match checked.and_then(|()| call(self.events.as_ref(), &self.key)) {
            Ok(()) => done,
            Err(reason) => {
                self.events.refused(&self.key, &reason);
                Outcome::Refused(reason)
            }
        }
    }
}

/// The point under the left edge of a row at (`x`, `y`) that is `height` high: where a menu of a key opens.
pub fn below(x: f32, y: f32, height: f32) -> (f32, f32) {
    (x, y + height)
}

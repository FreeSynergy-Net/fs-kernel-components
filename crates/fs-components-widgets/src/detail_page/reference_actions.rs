//! The actions of the card of one value of a reference field.
//!
//! Pattern: Adapter (the write port of the window seen as [`CardAction`]s) – the page only draws what the host answers: one action per
//! line of the menu of the referenced record, enabled when the host allows it, LOCKED with the reason when it refuses, never hidden.
//! No new trigger word: an action is the existing gesture `menu` with the entry of its line, for the record the value refers to.

use std::sync::Arc;

use fs_components_core::form_view::DrawCtx;
use fs_components_core::form_write::trigger::MENU;
use fs_components_core::form_write::{FormWrite, Gesture, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::row_commands::FireRow;

use super::Field;
use crate::field_card::CardAction;
use crate::icon::Glyph;

/// The text key of the one action drawn locked when the host offers no line for the record (the host says the words).
pub const NO_LINES: &str = "detail-page.reference-actions";

/// The origin the focus goes back to after a line asked something.
const ORIGIN: &str = "detail-page";

/// What the card of a reference value offers, as the window's write port answers.
pub struct ReferenceActions {
    write: Arc<dyn FormWrite>,
    say: Arc<dyn Fn(&str) -> String + Send + Sync>,
    events: Arc<FireRow>,
}

impl ReferenceActions {
    /// The actions as the write port and the words of the window `ctx` give them.
    pub fn in_window(ctx: &DrawCtx) -> Self {
        Self {
            write: Arc::clone(&ctx.write),
            say: Arc::clone(&ctx.say),
            events: Arc::new(FireRow::in_window(ctx)),
        }
    }

    /// The actions of the value at `index` of `field`; none when the field refers to nothing (no target, no key).
    pub fn of(&self, field: &Field, index: usize) -> Vec<CardAction> {
        let Some(key) = field.key_at(index) else {
            return Vec::new();
        };
        let lines = self.write.menu_lines(Some(key));
        if lines.is_empty() {
            return vec![self.without_lines(key)];
        }
        lines
            .into_iter()
            .map(|line| self.action(key, line))
            .collect()
    }

    /// The host offers no line: one locked action with the reason the host gives for the menu (never nothing, never hidden).
    fn without_lines(&self, key: &str) -> CardAction {
        let refused = self
            .write
            .may_fire(Gesture::new(MENU), Some(key))
            .err()
            .unwrap_or_else(|| WriteRefused::unbound(MENU));
        let line = MenuLine::plain((self.say)(NO_LINES)).locked(refused);
        self.draw(key, line)
    }

    /// One line of the menu of `key` as an action; the host's lock, or a refusal of `may_fire` for the line, locks it.
    fn action(&self, key: &str, line: MenuLine) -> CardAction {
        let refused = line.locked.clone().or_else(|| {
            self.write
                .may_fire(Gesture::menu_entry(&line.entry), Some(key))
                .err()
        });
        let line = match refused {
            Some(r) => line.locked(r),
            None => line,
        };
        self.draw(key, line)
    }

    fn draw(&self, key: &str, line: MenuLine) -> CardAction {
        let spoken = line.shown_label();
        if let (Some(refused), Some(why)) = (&line.locked, line.reason(&*self.say)) {
            return CardAction::new(Glyph::Forward, spoken, Arc::new(|| {}))
                .locked(refused.clone(), why);
        }
        let (events, key, entry) = (Arc::clone(&self.events), key.to_owned(), line.entry);
        CardAction::new(
            Glyph::Forward,
            spoken,
            Arc::new(move || events.run_entry(&key, ORIGIN, &entry)),
        )
    }
}

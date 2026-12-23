//! The action words of a keyboard (or any other caller) applied to a [`Sorter`].
//!
//! Pattern: Command — one `match` from an [`CommandWord`] (the navigation words of the key map, `data/key-actions.toml` of
//! `fs-components-form`) to the same methods a pointer uses. The words ARE the steps of the sorter: there is no enum beside them.

use fs_components_form::keymap::word;
use fs_kernel_types::contract_name::{CheckedName, CommandWord};

use super::model::{Chosen, Outcome, Pos, Refusal, Source};
use super::state::Sorter;

/// How far a page key goes.
const PAGE: usize = 10;

impl Sorter {
    /// Do one step, told as an action word. `confirm` and `activate` pick up the item under the cursor or put the held one down,
    /// `cancel` gives up the hold, `choose` reports the item under the cursor, the move words walk; any other word is ignored.
    pub fn command(&mut self, command: &CommandWord) -> Outcome {
        let toggles = matches!(command.as_str(), word::CONFIRM | word::ACTIVATE);
        match (self.grab.is_some(), command.as_str()) {
            (true, _) if toggles => self.drop_grabbed(),
            (true, word::CANCEL) => self.cancel(),
            (false, word::CANCEL) => Outcome::Ignored,
            (_, word::CHOOSE) => self.open(),
            (false, _) if toggles => match self.cursor.or_else(|| self.first_item()) {
                Some(pos) => self.grab_at(pos),
                None => Outcome::Refused(Refusal::Empty),
            },
            (_, word::MOVE_LEFT) => self.sideways(false),
            (_, word::MOVE_RIGHT) => self.sideways(true),
            _ => self.along(command),
        }
    }

    /// Choose the item under the cursor to be opened.
    pub fn open(&mut self) -> Outcome {
        match self.cursor_key() {
            Some(key) => Outcome::Chosen(Chosen::new(key, Source::Keyboard)),
            None => Outcome::Refused(Refusal::Empty),
        }
    }

    /// A click on the item with this key: the cursor goes there and the item is chosen.
    pub fn click(&mut self, key: &str) -> Outcome {
        match self.set_cursor(key) {
            Outcome::Cursor => Outcome::Chosen(Chosen::new(key, Source::Pointer)),
            other => other,
        }
    }

    /// Up, down, first, last, pages: within the lane of the cursor.
    fn along(&mut self, command: &CommandWord) -> Outcome {
        let Some(at) = self.cursor.or_else(|| self.first_item()) else {
            return Outcome::Refused(Refusal::Empty);
        };
        let len = self.lanes[at.lane].items.len();
        let last = len.saturating_sub(1);
        let target = match command.as_str() {
            word::MOVE_UP => at.index.saturating_sub(1),
            word::MOVE_DOWN => (at.index + 1).min(last),
            word::PAGE_UP => at.index.saturating_sub(PAGE),
            word::PAGE_DOWN => (at.index + PAGE).min(last),
            word::LINE_START => 0,
            word::LINE_END => last,
            _ => return Outcome::Ignored,
        };
        if target == at.index && self.cursor.is_some() {
            return Outcome::Refused(Refusal::AtEdge);
        }
        self.go(Pos {
            lane: at.lane,
            index: target,
        })
    }

    /// To the next lane to the left or right that can be entered.
    fn sideways(&mut self, right: bool) -> Outcome {
        let Some(at) = self.cursor.or_else(|| self.first_item()) else {
            return Outcome::Refused(Refusal::Empty);
        };
        let held = self.grab.as_ref().map(|g| g.origin.lane.clone());
        let lanes = &self.lanes;
        let ok = |l: usize| match &held {
            Some(origin) => lanes[l].open || lanes[l].key == *origin,
            None => !lanes[l].items.is_empty(),
        };
        let found = if right {
            (at.lane + 1..lanes.len()).find(|&l| ok(l))
        } else {
            (0..at.lane).rev().find(|&l| ok(l))
        };
        let Some(lane) = found else {
            return Outcome::Refused(Refusal::AtEdge);
        };
        let len = self.lanes[lane].items.len();
        let index = if self.grab.is_some() {
            at.index.min(len)
        } else {
            at.index.min(len.saturating_sub(1))
        };
        self.go(Pos { lane, index })
    }

    /// The cursor, or the held item, goes to `pos`.
    fn go(&mut self, pos: Pos) -> Outcome {
        if self.grab.is_some() {
            return self.carry_to(pos.lane, pos.index);
        }
        self.cursor = Some(pos);
        Outcome::Cursor
    }
}

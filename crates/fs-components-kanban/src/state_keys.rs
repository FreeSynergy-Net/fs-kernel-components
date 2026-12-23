//! The keyboard of the board: arrows, Shift+arrow, Space, Enter, Escape, N. What a key MEANS to a card (lift, put down, give up, open,
//! menu) is the one table of `card::keys` (`step`); here the board only walks the cursor (the container's part) and carries it out.
//! Ctrl is never taken: undo by key is `app.undo` of the host (one undo path, `Records::step_back`); the board only has the
//! "Undo" button of its notice.
//!
//! Pattern: State + Command (the keys of `BoardState`; split from `state.rs`).

use crate::requests::refusal;
use crate::source::BoardSource;
use crate::state::{Action, BoardState};
use fs_components_form::keymap::{KeyRoute, Meaning, WidgetKind, command, word};
use fs_components_widgets::card::keys::{Mode, Step, step};
use fs_components_widgets::keys::KeyEvent;
use fs_components_widgets::sortable_list::{Outcome, Refusal};
use fs_kernel_types::contract_name::{CheckedName, CommandWord};

/// The kind of widget of the key map (`[kind.kanban]` of the data file).
const KIND: &str = "kanban";

impl BoardState {
    /// The kind of widget the key map is asked for.
    #[must_use]
    pub fn kind() -> WidgetKind {
        WidgetKind::parse(KIND).unwrap_or_else(|_| unreachable!("the kind is a kebab word"))
    }

    /// The route of the keys of a board over the standard key map.
    #[must_use]
    pub fn standard_keys() -> KeyRoute {
        KeyRoute::new(Self::kind())
    }

    /// A key, as the key map of `route` means it. Arrows walk; the step words (Shift+arrow) move the card under the cursor by one step
    /// (no grabbing needed); `activate` holds and puts down; `confirm` opens, or puts down a held card; `cancel` gives up; `quick-entry`
    /// opens the quick entry of the cursor's column. A chord with Ctrl or Alt is bound to nothing, so it is left to the host:
    /// `Action::None`, nothing is written (one undo path: `app.undo`).
    pub fn key(&mut self, route: &KeyRoute, event: &KeyEvent, source: &dyn BoardSource) -> Action {
        let meaning = route.resolve(event);
        if self.quick.is_some() {
            return if meaning == Meaning::Word(command(word::CANCEL)) {
                self.quick = None;
                Action::Redraw
            } else {
                Action::None
            };
        }
        match meaning {
            Meaning::Word(w) => self.word(&w, source),
            // The board has no object action of its own: the cards carry theirs (the card component starts them).
            Meaning::Object(_) | Meaning::Free => Action::None,
        }
    }

    /// What the board does with a navigation word.
    pub fn word(&mut self, w: &CommandWord, source: &dyn BoardSource) -> Action {
        let mode = self.mode_of_cursor();
        match step(mode, w) {
            Step::Activate => {
                return self
                    .sorter
                    .cursor_key()
                    .map_or(Action::None, |k| Action::Open(k.to_owned()));
            }
            // a locked card asked to be lifted: the same road, which says why
            Step::Toggle | Step::Refuse => return self.toggle(source),
            Step::Cancel => return self.escape(),
            Step::Walk(walk) => return self.walk(&walk),
            Step::Menu | Step::Pass => {}
        }
        // At rest the table leaves these to the container: the board walks, moves a step, opens the quick entry, gives up.
        match w.as_str() {
            word::CANCEL => self.escape(),
            word::MOVE_UP
            | word::MOVE_DOWN
            | word::MOVE_LEFT
            | word::MOVE_RIGHT
            | word::LINE_START
            | word::LINE_END
            | word::PAGE_UP
            | word::PAGE_DOWN => self.walk(w),
            // A held card walks with the step words too (the held card is carried by arrows, shifted or not).
            word::STEP_UP | word::STEP_DOWN | word::STEP_LEFT | word::STEP_RIGHT
                if self.sorter.grabbed().is_some() =>
            {
                self.walk(&command(match w.as_str() {
                    word::STEP_UP => word::MOVE_UP,
                    word::STEP_DOWN => word::MOVE_DOWN,
                    word::STEP_LEFT => word::MOVE_LEFT,
                    _ => word::MOVE_RIGHT,
                }))
            }
            word::STEP_UP | word::STEP_DOWN | word::STEP_LEFT | word::STEP_RIGHT => {
                self.step(w, source)
            }
            word::QUICK_ENTRY if self.can_move => self
                .sorter
                .cursor()
                .and_then(|p| self.lane_key(p.lane))
                .map_or(Action::None, |c| Action::QuickOpen(c.to_owned())),
            _ => Action::None,
        }
    }

    /// How the card under the cursor stands, for the table of the keys: held by the keyboard, locked, or at rest.
    fn mode_of_cursor(&self) -> Mode {
        if self.sorter.grabbed().is_some() {
            Mode::Held
        } else if self
            .sorter
            .cursor_key()
            .is_some_and(|k| self.reasons.contains_key(k))
        {
            Mode::Locked
        } else {
            Mode::Rest
        }
    }

    pub(crate) fn escape(&mut self) -> Action {
        if self.sorter.grabbed().is_some() {
            self.sorter.cancel();
            self.grab_origin = None;
            return Action::Redraw;
        }
        if self.open.take().is_some()
            || self.notice.take().is_some()
            || self.question.take().is_some()
        {
            return Action::Redraw;
        }
        Action::None
    }

    pub(crate) fn walk(&mut self, command: &CommandWord) -> Action {
        match self.sorter.command(command) {
            Outcome::Refused(_) | Outcome::Ignored => Action::None,
            _ => Action::Redraw,
        }
    }

    pub(crate) fn toggle(&mut self, source: &dyn BoardSource) -> Action {
        if !self.can_move {
            if self.sorter.grabbed().is_none() {
                return Action::None;
            }
            return self.rights_gone().unwrap_or(Action::None);
        }
        let holding = self.sorter.grabbed().map(str::to_owned);
        let before = holding.as_deref().and_then(|k| self.predecessor(k));
        let origin = self.grab_origin.take();
        match self.sorter.command(&command(word::ACTIVATE)) {
            Outcome::Grabbed(card) => {
                self.grab_origin = Some((
                    self.predecessor(&card),
                    self.sorter.find(&card).map_or(0, |p| p.index),
                ));
                Action::Redraw
            }
            Outcome::Moved(m) => {
                // The held card was carried by arrows (the sorter moved it already); the same rules as for the pointer apply now.
                if let Err(reason) = source.can_drop(&m.item, &m.to.lane, None) {
                    self.load(source);
                    return self.refuse(&reason);
                }
                let (after_old, old_index) = origin.unwrap_or((before, m.from.index));
                self.finish(&m, old_index, after_old, (None, None), false)
            }
            Outcome::Refused(Refusal::Locked) => {
                let reason = self
                    .sorter
                    .cursor_key()
                    .and_then(|k| self.reasons.get(k).cloned())
                    .unwrap_or_else(|| refusal("locked", "This card cannot be moved."));
                self.refuse(&reason)
            }
            Outcome::Unchanged | Outcome::Cancelled | Outcome::Carried => Action::Redraw,
            _ => Action::None,
        }
    }

    /// Shift+arrow: one step of the card under the cursor (up or down in its column; left or right into the next column, at the
    /// same index or the end).
    pub(crate) fn step(&mut self, direction: &CommandWord, source: &dyn BoardSource) -> Action {
        if !self.can_move || self.sorter.grabbed().is_some() {
            return Action::None;
        }
        let Some(at) = self.sorter.cursor() else {
            return Action::None;
        };
        let lanes = self.sorter.lanes();
        let len = lanes[at.lane].items.len();
        let Some(card) = lanes[at.lane].items.get(at.index).map(|i| i.key.clone()) else {
            return Action::None;
        };
        let (lane, index) = match direction.as_str() {
            word::STEP_UP if at.index > 0 => (at.lane, at.index - 1),
            word::STEP_DOWN if at.index + 1 < len => (at.lane, at.index + 1),
            word::STEP_LEFT if at.lane > 0 => (at.lane - 1, at.index),
            word::STEP_RIGHT if at.lane + 1 < lanes.len() => (at.lane + 1, at.index),
            _ => return Action::None,
        };
        let column = lanes[lane].key.clone();
        let index = index.min(lanes[lane].items.len());
        self.place(&card, &column, index, source, false)
    }
}

//! The words of the key map: an action word and the kind of widget it is asked of.
//!
//! Pattern: Value Object (parse, don't validate) – a word or a kind is a kebab-case name, checked ONCE where it comes in (the data
//! file, a person's setting); everything after that holds the checked value. The vocabulary itself is data (`data/key-actions.toml`):
//! the constants of [`word`] are only the NAMES a handler matches on, and a kit row holds every one of them to the file.

use std::fmt;

use super::KeyMapError;

/// The names the handlers match on. Each must be a word of the shipped file (kit row `every_handler_word_is_in_the_data`).
pub mod word {
    /// Up one item.
    pub const MOVE_UP: &str = "move-up";
    /// Down one item.
    pub const MOVE_DOWN: &str = "move-down";
    /// Left, or to the previous lane.
    pub const MOVE_LEFT: &str = "move-left";
    /// Right, or to the next lane.
    pub const MOVE_RIGHT: &str = "move-right";
    /// To the start of the line or lane.
    pub const LINE_START: &str = "line-start";
    /// To the end of the line or lane.
    pub const LINE_END: &str = "line-end";
    /// A page up.
    pub const PAGE_UP: &str = "page-up";
    /// A page down.
    pub const PAGE_DOWN: &str = "page-down";
    /// Accept: what Enter means to a widget.
    pub const CONFIRM: &str = "confirm";
    /// Use the thing under the cursor: what the space bar means to a widget.
    pub const ACTIVATE: &str = "activate";
    /// Give up.
    pub const CANCEL: &str = "cancel";
    /// Delete the object (an object action: starts the bound workflow).
    pub const DELETE: &str = "delete";
    /// Delete backwards (text-like).
    pub const DELETE_BACK: &str = "delete-back";
    /// Open the context menu.
    pub const MENU: &str = "menu";
    /// Choose the item under the cursor and report it.
    pub const CHOOSE: &str = "choose";
    /// Move the thing under the cursor one step up (board).
    pub const STEP_UP: &str = "step-up";
    /// Move the thing under the cursor one step down (board).
    pub const STEP_DOWN: &str = "step-down";
    /// Move the thing under the cursor one step left (board).
    pub const STEP_LEFT: &str = "step-left";
    /// Move the thing under the cursor one step right (board).
    pub const STEP_RIGHT: &str = "step-right";
    /// Open the quick entry of the column (board).
    pub const QUICK_ENTRY: &str = "quick-entry";
}

/// Is `text` kebab-case: lower-case letters and digits, single hyphens, a letter first?
fn is_kebab(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !text.ends_with('-')
        && !text.contains("--")
}

/// What a key means to a widget, as a name (`move-up`, `delete`). Which family it is in comes from the data, never from the name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActionWord(String);

impl ActionWord {
    /// The word for `text`.
    ///
    /// # Errors
    /// [`KeyMapError::BadWord`] when `text` is not kebab-case.
    pub fn parse(text: &str) -> Result<Self, KeyMapError> {
        if is_kebab(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(KeyMapError::BadWord(text.to_owned()))
        }
    }

    /// One of the constants of [`word`]: the name a handler matches on, as a value to tell a state machine. A constant that is not
    /// kebab-case is a mistake of the code, caught by the kit row that parses every one of them.
    #[must_use]
    pub fn fixed(name: &'static str) -> Self {
        debug_assert!(is_kebab(name), "{name} is not kebab-case");
        Self(name.to_owned())
    }

    /// The word as text (a handler matches it against the constants of [`word`]).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActionWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The kind of widget a map is asked for (`card`, `kanban`, `sortable-list`): the key of the per-kind overrides.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetKind(String);

impl WidgetKind {
    /// The kind for `text`.
    ///
    /// # Errors
    /// [`KeyMapError::BadKind`] when `text` is not kebab-case.
    pub fn parse(text: &str) -> Result<Self, KeyMapError> {
        if is_kebab(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(KeyMapError::BadKind(text.to_owned()))
        }
    }

    /// The kind as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The two families of words (the data says which word is in which).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// UI-local: the widget itself handles it ([`super::Acts`]).
    Navigation,
    /// The object's action (`delete`, `open`): a key starts the BOUND WORKFLOW exactly like the button ([`super::ObjectActions`]).
    ObjectAction,
}

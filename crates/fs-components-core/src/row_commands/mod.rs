//! `RowCommands`: what every record row says to its owner, the same two words as the card: `activate` and `menu`. One module for every
//! component that shows records (task row, contact row, tile, calendar item, board card): the way of a menu line lives here once.
//!
//! Pattern: Observer ([`RowEvents`], the row's counterpart of `CardEvents`: the owner is told, every method has a default) + Adapter
//! ([`RowCommands`] turns a click, Enter, a right click, Shift+F10 and the Menu key into those two calls, one table for all rows) +
//! Mediator ([`FireRow`] with `flow`: the write port and the window's overlays). Deviation from the card: a row names its record by
//! a plain key (a task key, a person key), not by an IRI, so the events take `&str`.
//! The two words are the slots `activate` and `menu` of the blocks `contact-row`, `task-row`, `program-row`, `tile-grid`,
//! `calendar-grid` and `page-tree-row` (`trigger::ACTIVATE`, `trigger::MENU`, the same as at `card`). The key table is
//! [`crate::keys::is_menu`], not a second one.
//!
//! A locked row (a reason given) or a row the owner does not allow (`allowed`) does nothing and says why: the call comes back as
//! [`Outcome::Refused`] and the owner is told with [`RowEvents::refused`]; the look of a locked row is the `disabled` decorator's.

mod choosing;
mod commands;
mod double_click;
mod events;
mod fire;
mod flow;
mod open_key;

pub use choosing::ChoosingRows;
pub use commands::{RowCommands, below};
pub use double_click::{ClickClock, ClickInterval, DoubleClick, IntervalError, SystemClickClock};
pub use events::{NoRowEvents, RowEvents};
pub use fire::{FireRow, OpenMenu, SaidTo};
pub use open_key::is_open;

pub use crate::form_write::trigger::{ACTIVATE, MENU, OPEN};

use fs_kernel_decision::Refusal;

/// What a key or a gesture on a row came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Nothing for the row (the key is the owner's or the window's).
    Nothing,
    /// The trigger `activate` was told to the owner.
    Activated,
    /// The trigger `menu` was told to the owner.
    Menu,
    /// The trigger `open` was told to the owner (a double click, or Ctrl+Enter).
    Opened,
    /// Not done, and why (a locked row, a refusal).
    Refused(Refusal),
}

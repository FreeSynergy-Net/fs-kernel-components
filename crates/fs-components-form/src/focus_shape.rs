//! Moving the keyboard over things laid out in rows and columns: the one 2D rule tiles and grids share.
//!
//! Pattern: Strategy + Memento – a pure rule from (where, which key) to where, built on [`roving::next`] (the arrow of an axis goes
//! to the next or the previous, Home and End go to the ends, the end wraps when the pattern asks for it), plus the one fact a 2D
//! move needs beyond the position: the column the person aims at (a move up or down keeps it, a move along a row sets it). A
//! short last row is met by clamping to its last thing. K-list-5 (H-1): the part tiles (`Tiles`) and grids (`Grid`) share, so it
//! is its own small object and neither kind copies it (§7a.3).

use std::num::NonZeroUsize;
use std::sync::{Mutex, PoisonError};

use crate::capability::{Done, Told};
use crate::component::ViewState;
use crate::key::{Key, KeyEvent};
use crate::roving::{self, Axis};

/// The key of the parked aim.
const AIM_KEY: &str = "focus-aim";

/// Pattern: Value Object – how many things stand in one row; never zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Columns(NonZeroUsize);

impl Columns {
    /// A row of `count` things; `None` for zero.
    #[must_use]
    pub fn of(count: usize) -> Option<Self> {
        NonZeroUsize::new(count).map(Self)
    }

    /// One thing per row: a plain list.
    #[must_use]
    pub fn one() -> Self {
        Self(NonZeroUsize::MIN)
    }

    /// How many things stand in a row.
    #[must_use]
    pub fn get(self) -> usize {
        self.0.get()
    }
}

/// Pattern: Value Object – what happens at the end of a row or a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Wrap {
    /// The end joins the start.
    Around,
    /// The keyboard stays at the end (clamp).
    Stop,
}

/// What the shape keeps: the row length and the column aimed at, with the thing the aim was set at (a keyboard moved by something
/// else, a click, aims at the column it stands in).
#[derive(Debug)]
struct Aim {
    columns: Columns,
    column: Option<usize>,
    set_at: Option<usize>,
}

/// Pattern: Strategy + Memento (keeper) – the 2D focus of things in rows of `columns`. Told, not read: the host tells it how
/// many things stand in a row ([`FocusShape::arrange`]) and asks it where a key goes ([`FocusShape::go`]).
#[derive(Debug)]
pub struct FocusShape {
    wrap: Wrap,
    aim: Mutex<Aim>,
}

impl FocusShape {
    /// A shape that ends as `wrap` says, one thing per row until the host arranges more.
    #[must_use]
    pub fn new(wrap: Wrap) -> Self {
        Self {
            wrap,
            aim: Mutex::new(Aim {
                columns: Columns::one(),
                column: None,
                set_at: None,
            }),
        }
    }

    /// Tell the shape how many things stand in a row (the room decides, the host tells).
    pub fn arrange(&self, columns: Columns) -> Told {
        let mut aim = self.aim.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = std::mem::replace(&mut aim.columns, columns) != columns;
        // an aim in a column the narrower rows no longer have is the last column of the new rows
        aim.column = aim.column.map(|column| column.min(columns.get() - 1));
        Told::Yes(changed_to_done(changed))
    }

    /// How many things stand in a row.
    #[must_use]
    pub fn columns(&self) -> Columns {
        self.aim
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .columns
    }

    /// Where the keyboard goes from `at` among `len` things when `key` is pressed: the thing it lands on, or `None` when the key
    /// is no move or there is nothing to land on. Up and down move by a row and keep the aimed column (a short last row is met
    /// by its last thing); left and right move by one thing and set the aim; Home and End go to the ends of the row, with
    /// control to the ends of all things.
    pub fn go(&self, len: usize, at: Option<usize>, key: KeyEvent) -> Option<usize> {
        let mut aim = self.aim.lock().unwrap_or_else(PoisonError::into_inner);
        let columns = aim.columns.get();
        let wrap = self.wrap == Wrap::Around;
        let none = |_: usize| false;
        // a short last row is met by its last thing
        let into_row = |row: usize, column: usize| {
            len.checked_sub(1)
                .map(|last| (row * columns + column).min(last))
        };
        let row = at.map(|at| at / columns);
        let to = match key.key {
            Key::Left | Key::Right => {
                roving::next(len, at, key.key, Axis::Horizontal, wrap, &none)?
            }
            Key::Up | Key::Down => {
                let to_row = roving::next(
                    len.div_ceil(columns),
                    row,
                    key.key,
                    Axis::Vertical,
                    wrap,
                    &none,
                )?;
                // the aim holds while the keyboard stays where the aim put it; anywhere else it aims at its own column
                let aimed = match (aim.column, aim.set_at) {
                    (Some(column), set_at) if set_at.is_none() || set_at == at => Some(column),
                    _ => at.map(|at| at % columns),
                };
                // a taken-over aim may be wider than the rows (it was parked before the room was told): clamp where it is used
                let to = into_row(to_row, aimed.unwrap_or(0).min(columns - 1))?;
                aim.set_at = Some(to);
                aim.column = aimed;
                return Some(to);
            }
            Key::Home | Key::End if key.ctrl => {
                roving::next(len, at, key.key, Axis::Horizontal, wrap, &none)?
            }
            Key::Home => into_row(row?, 0)?,
            Key::End => into_row(row?, columns - 1)?,
            _ => return None,
        };
        aim.column = Some(to % columns);
        aim.set_at = Some(to);
        Some(to)
    }

    /// The aim as view state, to be handed to another component; an aim at the first column is nothing to keep (so a view without an aim leaves an older aim of the taker in place; `take_over` says the same).
    #[must_use]
    pub fn keep(&self) -> ViewState {
        let column = self
            .aim
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .column;
        let mut view = ViewState::EMPTY;
        if let Some(column) = column.filter(|c| *c > 0) {
            view.push(AIM_KEY, &column.to_string());
        }
        view
    }

    /// Take over the aim another component kept; a view without one leaves this one alone.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let taken = view
            .entries()
            .into_iter()
            .find(|(key, _)| key == AIM_KEY)
            .and_then(|(_, text)| text.parse::<usize>().ok());
        let Some(taken) = taken else {
            return Told::Yes(Done::Unchanged);
        };
        let mut aim = self.aim.lock().unwrap_or_else(PoisonError::into_inner);
        let was = aim.column.replace(taken);
        aim.set_at = None;
        // kept as parked: the rows may not be arranged yet, so the clamp is made where the aim is used and at `arrange`
        Told::Yes(changed_to_done(was != Some(taken)))
    }
}

fn changed_to_done(changed: bool) -> Done {
    if changed {
        Done::Changed
    } else {
        Done::Unchanged
    }
}

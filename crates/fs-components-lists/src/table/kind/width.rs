//! The width of a column and the widths a mounted table keeps.
//!
//! Pattern: Memento – the widths are the view state only a table has: they are parked as typed entries (`column-width-<part>`)
//! and taken back by the next table, so they survive a switch of the component.

use std::num::NonZeroU16;
use std::sync::{Mutex, PoisonError};

use fs_components_form::capability::{Done, Told};
use fs_components_form::component::{ViewKey, ViewState};
use fs_kernel_types::BasicType;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::{BasicKind, PartName, ValueKind, Written};

/// The head of the key of a width entry; the part name follows.
const KEY_HEAD: &str = "column-width-";

/// Pattern: Value Object – the width of one column in logical pixels; never zero (a zero column is hidden, not narrow).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnWidth(NonZeroU16);

impl ColumnWidth {
    /// The width `pixels`; `None` for zero (the way a column is hidden is a state, not a width).
    #[must_use]
    pub fn of(pixels: u16) -> Option<Self> {
        NonZeroU16::new(pixels).map(Self)
    }

    /// The width in logical pixels.
    #[must_use]
    pub fn pixels(self) -> u16 {
        self.0.get()
    }
}

/// Pattern: Memento (keeper) – the widths the person gave to columns, by part. Told, not read: the table asks it for one
/// column and tells it a new width.
#[derive(Debug, Default)]
pub struct ColumnWidths {
    set: Mutex<Vec<(PartName, ColumnWidth)>>,
}

impl ColumnWidths {
    /// The width of the column showing `part`, if the person gave it one.
    #[must_use]
    pub fn of(&self, part: &PartName) -> Option<ColumnWidth> {
        let set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        set.iter().find(|(p, _)| p == part).map(|(_, w)| *w)
    }

    /// Give the column showing `part` the width `width`.
    pub fn set(&self, part: &PartName, width: ColumnWidth) -> Told {
        let mut set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = if let Some(entry) = set.iter_mut().find(|(p, _)| p == part) {
            std::mem::replace(&mut entry.1, width) != width
        } else {
            set.push((part.clone(), width));
            true
        };
        Told::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }

    /// The widths as view state, ordered by part so that equal widths are equal state.
    #[must_use]
    pub fn keep(&self) -> ViewState {
        let mut set = self
            .set
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        set.sort_by(|a, b| a.0.cmp(&b.0));
        let kind = BasicKind::of(BasicType::Text);
        let entries = set.iter().filter_map(|(part, width)| {
            let key = ViewKey::parse(&format!("{KEY_HEAD}{}", part.as_str())).ok()?;
            let text = width.pixels().to_string();
            let value = kind.as_ref()?.check(&Written::new(&text)).ok()?;
            Some((key, value))
        });
        ViewState(entries.collect())
    }

    /// Take over the widths another table parked; entries of other components are left alone. A view that holds ANY width
    /// entry replaces ALL widths of this table; a view that holds none keeps them as they are.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let mut taken: Vec<(PartName, ColumnWidth)> = view
            .0
            .iter()
            .filter_map(|(key, value)| {
                let part = PartName::parse(key.as_str().strip_prefix(KEY_HEAD)?).ok()?;
                let width = ColumnWidth::of(value.as_str().parse().ok()?)?;
                Some((part, width))
            })
            .collect();
        if taken.is_empty() {
            return Told::Yes(Done::Unchanged);
        }
        taken.sort_by(|a, b| a.0.cmp(&b.0));
        let mut set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        let mut was = set.clone();
        was.sort_by(|a, b| a.0.cmp(&b.0));
        let changed = was != taken;
        *set = taken;
        Told::Yes(if changed {
            Done::Changed
        } else {
            Done::Unchanged
        })
    }
}

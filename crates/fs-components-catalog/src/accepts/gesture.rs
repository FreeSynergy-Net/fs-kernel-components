//! The names of the command slots: a slot is a GESTURE of the person at the block, never a command name or a channel of a form.
//!
//! Pattern: Specification (one rule, `is_gesture_slot`) over a closed word list; the list is the data file
//! `contract/triggers.toml`, which `fs-components-form` (`trigger::all`) reads too (a test of each crate pins it).

use super::slot::{Slot, SlotKind};
use fs_components_contract::{TriggerWord, trigger_words};

/// The five trigger words of the old list (the full list is `trigger_words()`).
#[deprecated(
    since = "0.9.0",
    note = "the old five; the full list is `trigger_words()` (contract/triggers.toml)"
)]
pub const TRIGGERS: [&str; 5] = ["activate", "menu", "drop", "quick-add", "create"];

/// Whether `name` is a gesture slot of a block with these `parts`: a trigger word, or `<part>-<trigger word>` for a gesture at a
/// part that is no record of the block (for example a later `column-menu`).
#[must_use]
pub fn is_gesture_slot(name: &str, parts: &[&str]) -> bool {
    let words = trigger_words();
    // the outer edge: the slot name is text, a trigger word is made of it once
    TriggerWord::parse(name).is_ok_and(|word| words.contains(&word))
        || words.iter().any(|word| {
            name.strip_suffix(word.as_str())
                .and_then(|rest| rest.strip_suffix('-'))
                .is_some_and(|part| parts.contains(&part))
        })
}

/// The command slots whose name is no gesture slot of the block (in file order).
pub(super) fn misnamed<'a>(slots: &'a [Slot], parts: &[&str]) -> Vec<&'a str> {
    slots
        .iter()
        .filter(|s| s.kind == SlotKind::Command && !is_gesture_slot(&s.name, parts))
        .map(|s| s.name.as_str())
        .collect()
}

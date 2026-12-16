//! Why the manual order is locked while a column sort is active.
//!
//! Pattern: Value Object with a data default – the refusal word is `data/sorting.toml`, read once; never a literal in a caller.

use std::sync::OnceLock;

use crate::state::Reason;

/// The refusal of a manual move while the set is sorted by a column.
///
/// # Panics
/// Never for the shipped data file (a test reads it).
#[must_use]
pub fn order_locked() -> Reason {
    static WORDS: OnceLock<(u16, String)> = OnceLock::new();
    let (status, word) = WORDS.get_or_init(|| {
        let table: toml::Table = include_str!("../../data/sorting.toml")
            .parse()
            .expect("data/sorting.toml is valid");
        let locked = &table["order_locked"];
        let status = locked["status"]
            .as_integer()
            .and_then(|n| u16::try_from(n).ok());
        let word = locked["word"].as_str().map(str::to_owned);
        (
            status.expect("data/sorting.toml: order_locked.status"),
            word.expect("data/sorting.toml: order_locked.word"),
        )
    });
    Reason::refused(*status, word)
}

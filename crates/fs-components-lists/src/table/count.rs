//! What a table says about its columns to a screen reader.
//!
//! Pattern: none – pure functions of what the table knows.

/// `aria-colcount` of a table: the caller's own total when it gave one; else, when a column is dropped for want of room, the number
/// of ALL columns (a screen reader then knows some are hidden); else none (every column is shown).
pub(super) fn colcount(of: Option<(usize, usize)>, cols: usize, dropped: bool) -> Option<usize> {
    of.map(|(_, all)| all).or_else(|| dropped.then_some(cols))
}

/// Whether the cells carry `aria-colindex` (their real column, so the gap of a dropped column is named): when the caller gave a total
/// or a column is dropped.
pub(super) fn colindexed(of: Option<(usize, usize)>, dropped: bool) -> bool {
    of.is_some() || dropped
}

//! Where a column goes.
//!
//! Pattern: Value Object – a closed set of two places; a position is never a bare index (the drag of a head lands before another).

use fs_components_form::sorting::ColumnKey;

/// Pattern: Value Object – the place a moved column takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Before this column.
    Before(ColumnKey),
    /// At the end.
    End,
}

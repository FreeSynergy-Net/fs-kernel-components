//! The look: one way to show a value of one kind.
//!
//! Pattern: Strategy - one object per look, in one file; a new look is a new file and touches no other.

use crate::LookName;

/// Pattern: Strategy - one way to show a value of one kind.
///
/// `Value` is the kind's value (clock: instant, zone and the day part the host told; weather: code and day part). `Shown` is what the
/// look hands back: a plain description the kind's component paints with the shared primitives (clock: a face of ticks and hands as
/// token names; weather: a freedesktop icon name and a text id). Geometry, colours and icons come from data and the external icon
/// set, never from literals in a look.
pub trait Look: Send + Sync {
    /// The kind's value.
    type Value;
    /// What the look hands back.
    type Shown;

    /// The name the registry knows this look by.
    fn name(&self) -> &LookName;

    /// Shows `value`. Pure: the same value gives the same description; no clock and no OS call (the host tells the time and the day
    /// part). A look always shows something, so this cannot fail.
    fn show(&self, value: &Self::Value) -> Self::Shown;
}

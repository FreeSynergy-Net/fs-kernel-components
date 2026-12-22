//! The look: one way to show a value of one kind.
//!
//! Pattern: Strategy - one object per look, in one file; a new look is a new file and touches no other. It is `Keyed`, so the one
//! registry of variants (`fs-kernel-registry`) holds it under its name.

use fs_kernel_registry::Keyed;

/// Pattern: Strategy - one way to show a value of one kind. Its key (`Keyed::key`) is its name, a [`LookName`](crate::LookName).
///
/// `Value` is the kind's value (clock: the local time and the day part the host told; weather: code and day part). `Shown` is what the
/// look hands back: a plain description the kind's component paints with the shared primitives (clock: a face of ticks and hands as
/// token names; weather: a freedesktop icon name and a text id). Geometry, colours and icons come from data and the external icon
/// set, never from literals in a look.
pub trait Look: Keyed + Send + Sync {
    /// The kind's value.
    type Value;
    /// What the look hands back.
    type Shown;

    /// Shows `value`. Pure: the same value gives the same description; no clock and no OS call (the host tells the time and the day
    /// part). A look always shows something, so this cannot fail; a bad value is refused where it is parsed.
    fn show(&self, value: &Self::Value) -> Self::Shown;
}

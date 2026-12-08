//! The conformance rows of the capabilities, run by the test of every implementor.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use crate::capability::ShowsMany;
use crate::state::{HasState, StateName};

/// Pattern: Value Object – what a kit row found. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KitFault {
    /// A listed state was told and does not hold (A3.4).
    NotHeld(StateName),
    /// A state holds with another reason than the one told (A3.4).
    ReasonLost(StateName),
    /// A switch of component changed the shared view state (A2.5).
    ViewChanged,
}

/// A3.4: every state of the block's `listed` is told through its ruling and read back with its reason; `Nothing` on `Use`
/// gives `hidden`, never `disabled`.
#[must_use]
pub fn check_states(element: &dyn HasState, listed: &[StateName]) -> Vec<KitFault> {
    todo!(
        "CV-3e body, after the trait review: {} {listed:?}",
        element.states().decided().len()
    )
}

/// A2.5: `first` has a set view state; after handing it to `other` and on to `back` (the first component again) it is the
/// same at every step.
#[must_use]
pub fn check_switch(
    first: &dyn ShowsMany,
    other: &dyn ShowsMany,
    back: &dyn ShowsMany,
) -> Vec<KitFault> {
    todo!(
        "CV-3d body, after the trait review: {:?} {:?} {:?}",
        first.many().selected(),
        other.many().selected(),
        back.many().selected()
    )
}

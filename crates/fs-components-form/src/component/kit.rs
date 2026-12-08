//! The conformance rows of the capabilities, run by the test of every implementor.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use super::Mounted;
use crate::capability::Capabilities;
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
    /// What the element reports is not what it implements.
    CapabilitiesWrong,
}

/// A3.4: every state of the block's `listed` is told through its ruling and read back with its reason; `Nothing` on `Use`
/// gives `hidden`, never `disabled`.
#[must_use]
pub fn check_states(element: &dyn HasState, listed: &[StateName]) -> Vec<KitFault> {
    todo!(
        "CV-3e body: {} {listed:?}",
        element.states().decided().len()
    )
}

/// A2.5: `first` has a set view state; after handing it to `other` and on to `back` (the first component again) it is the
/// same at every step.
#[must_use]
pub fn check_switch(first: &dyn Mounted, other: &dyn Mounted, back: &dyn Mounted) -> Vec<KitFault> {
    todo!(
        "CV-3d body: {:?} {:?} {:?}",
        first.parked(),
        other.parked(),
        back.parked()
    )
}

/// Every capability trait the element implements is reported by it, nothing else: `implemented` is filled by the test with
/// one entry per trait the type implements, and its own states.
#[must_use]
pub fn check_capabilities(element: &dyn Mounted, implemented: &Capabilities<'_>) -> Vec<KitFault> {
    todo!(
        "CV-3d body: {} {}",
        element.capabilities().states.decided().len(),
        implemented.states.decided().len()
    )
}

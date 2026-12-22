//! The conformance rows of the capabilities, run by the test of every implementor.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use super::word_name;
use crate::state::StateName;

mod backdrop;
mod chooses;
mod projection;
mod renew;
mod states;
mod switch;
mod viewport;

pub use backdrop::check_backdrop;
pub use chooses::check_chooses_from;
pub use projection::check_projection;
pub use renew::check_renew;
pub use states::{check_states, check_withheld};
pub use switch::{check_capabilities, check_switch};
pub use viewport::check_viewport;

word_name!(
    /// A capability by name: the field of [`Capabilities`](crate::capability::Capabilities), in kebab case (`shows-many`).
    CapabilityName
);

/// Pattern: Value Object – what a kit row found. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum KitFault {
    /// A listed state was told and does not hold (A3.4).
    NotHeld(StateName),
    /// A state holds with another reason than the one told (A3.4).
    ReasonLost(StateName),
    /// A switch of component changed the shared view state (A2.5).
    ViewChanged,
    /// What the element reports is not what it implements.
    CapabilitiesWrong,
    /// A capability does not read back what the last read said, or lost view state over it (A6.1).
    NotRenewed(CapabilityName),
    /// The state holds and a draft was written all the same.
    NotRefused(StateName),
    /// A row of the viewport kit failed (the row's name).
    ViewportRow(&'static str),
    /// A row of the projection kit failed (the row's name).
    ProjectionRow(&'static str),
    /// A row of the backdrop kit failed (the row's name).
    BackdropRow(&'static str),
    /// A row of the chooses-from kit failed (the row's name).
    ChoosesRow(&'static str),
}

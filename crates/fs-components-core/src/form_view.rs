//! The one entry of a component that draws a form. The neutral roots (`FormView`, `Mounted`, `DrawCtx`, `said_or`) are in
//! `fs-components-form`; the Blinc extensions ([`BlincFormView`], [`BlincMounted`]) are in
//! `form_view_blinc.rs`. Reading comes in as `FormInput`, writing goes out through `FormWrite`, texts through `say` (MF2 keys).
//!
//! Pattern: Extension Interface (neutral root + Blinc extension) over an Abstract Factory; this file names the Blinc extensions and the prelude.

pub use crate::form_view_blinc::{BlincFormView, BlincMounted};

/// The names of the Blinc half a component that draws a form imports (the form contract itself comes from `fs_components_form`).
pub mod prelude {
    pub use super::{BlincFormView, BlincMounted};
}

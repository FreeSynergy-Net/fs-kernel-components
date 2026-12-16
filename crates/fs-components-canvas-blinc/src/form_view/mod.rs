//! The block `canvas` as a form view.
//!
//! Pattern: Facade – declares and re-exports; the view is `view.rs`, the handle `mounted.rs`, the slot sender over the write port
//! of the host `sender.rs`, the painter that keeps its widget `kept.rs`, the start data `start.rs`.

mod kept;
mod mounted;
mod permits;
mod sender;
mod start;
mod view;

pub use kept::KeptPainter;
pub use view::{Assembled, View, WIDGET};

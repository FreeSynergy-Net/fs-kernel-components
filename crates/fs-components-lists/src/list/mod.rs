//! The component base of every list kind: the trait `List`, its model and its catalog entry (H-1, package W1).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. The mount (W2), the binding to a form (W3) and
//! the adapters of the old views (W4) come in later packages; nothing here draws.

mod component;
mod item;
mod model;
mod part;
mod shaped;
mod widget;

pub use component::ListComponent;
pub use item::ListItem;
pub use model::ListModel;
pub use part::PartSpec;
pub use shaped::ListShaped;
pub use widget::{List, MountedList};

//! The component base of every list kind: the trait `List`, its model and its catalog entry (H-1, package W1).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. The mount (`mount.rs`, `mounted.rs`, W2), the binding to a form (W3) and
//! the adapters of the old views (W4) come in later packages; nothing here draws.

mod component;
mod draw;
mod item;
mod model;
mod more;
mod mount;
mod mounted;
mod pages;
mod part;
mod problem;
mod shaped;
mod widget;
mod window;

pub use component::ListComponent;
pub use item::ListItem;
pub use model::ListModel;
pub use more::{MoreAsked, NobodyAsked};
pub use pages::{NoPages, RowPages};
pub use part::PartSpec;
pub use problem::ListProblem;
pub use shaped::ListShaped;
pub use widget::{List, MountedList};

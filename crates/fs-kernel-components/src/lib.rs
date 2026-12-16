//! The component registry standard: which component draws which widget, filled only by sources.
//!
//! Pattern: Registry + Strategy (sources) + Null Object – one lookup from the widget of a block (catalog DATA) to the package of
//! the component that draws it; a source says where packages come from, a missing package is `None`, a duplicate is refused.
//! The package type is the caller's (`ComponentRegistry<P>`): this crate knows no toolkit, so a view lives in the crate that has one.

mod component;
mod kit;
mod refused;
mod registry;
mod source;
mod widget_name;

pub use component::Component;
pub use kit::{ComponentFault, check_component_registry};
pub use refused::ComponentRefused;
pub use registry::ComponentRegistry;
pub use source::ComponentSource;
pub use widget_name::WidgetName;

//! The component registry: which component draws which widget, filled only by sources.
//!
//! Pattern: Registry + Strategy (sources) + Null Object – one lookup from the widget of a block (catalog DATA) to the view
//! that draws it; a package says what a component brings, a source says where packages come from, a missing view is `None`.

mod kit;
mod linked;
mod package;
mod refused;
mod registry;
mod source;
mod widget_name;

pub use kit::{ComponentFault, check_component_registry};
pub use linked::LinkedComponents;
pub use package::ComponentPackage;
pub use refused::ComponentRefused;
pub use registry::ComponentRegistry;
pub use source::ComponentSource;
pub use widget_name::WidgetName;

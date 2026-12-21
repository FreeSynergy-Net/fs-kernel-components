//! The component registry for Blinc: the package that makes a view, and the source of the packages compiled in.
//!
//! Pattern: Abstract Factory + Registry – the std-only half (`WidgetName`, `ComponentRegistry<P>`, `ComponentSource<P>`, the kit)
//! lives in `fs-kernel-components`; here the package type is a Blinc one, so the registry of views is that registry over it.

mod linked;
mod package;
mod registry;
mod style_sheet;

pub use fs_components_commands::TextKey as WordKey;
pub use fs_kernel_components::{
    Component, ComponentFault, ComponentRefused, ComponentSource, WidgetName,
    check_component_registry,
};
pub use linked::LinkedComponents;
pub use package::ComponentPackage;
pub use registry::{ComponentRegistry, PackageAssets, PackageSource};
pub use style_sheet::StyleSheet;

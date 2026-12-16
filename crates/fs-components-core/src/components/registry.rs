//! The registry of Blinc components.
//!
//! Pattern: Registry – the registry of the std-only standard, over the package that makes a Blinc view.

use std::sync::Arc;

use super::ComponentPackage;

/// Pattern: Registry – widget -> package, packages shared (`Arc`) so a source can hand out its list again.
pub type ComponentRegistry = fs_kernel_components::ComponentRegistry<Arc<dyn ComponentPackage>>;

/// Pattern: Strategy – a source of Blinc packages.
pub type PackageSource = dyn fs_kernel_components::ComponentSource<Arc<dyn ComponentPackage>>;

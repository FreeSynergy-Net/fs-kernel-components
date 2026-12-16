//! The views as a list: the old way, kept as a deprecated adapter over [`crate::linked`] until the next breaking release.
//!
//! Pattern: Adapter (deprecated) – the list is the packages of the linked source in its order, each asked for its view; nothing is named here.

use fs_components_core::components::PackageSource;
use fs_components_core::form_view::BlincFormView;

/// Every component that draws a form (Blinc family), one view each, in the order of the linked list.
#[deprecated(
    since = "0.10.0",
    note = "ask the registry: `fs_components::standard()` and `ComponentRegistry::package_of`; removed at the next breaking release (0.11.0 at the earliest)"
)]
#[must_use]
pub fn views() -> Vec<Box<dyn BlincFormView>> {
    let linked = crate::linked();
    let source: &PackageSource = &linked;
    source.packages().iter().map(|p| p.view()).collect()
}

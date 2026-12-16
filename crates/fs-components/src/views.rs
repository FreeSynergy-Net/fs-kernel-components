//! The views as a list: the old way, kept as a deprecated adapter over [`crate::standard`] until the next breaking release.
//!
//! Pattern: Adapter (deprecated) – the list is the packages of the standard registry, each asked for its view; nothing is named here.

use fs_components_core::components::ComponentPackage;
use fs_components_core::form_view::BlincFormView;

/// Every component that draws a form (Blinc family), one view each, in widget order.
#[deprecated(
    since = "0.10.0",
    note = "ask the registry: `fs_components::standard()` and `ComponentRegistry::view_of`; removed at the next breaking release"
)]
#[must_use]
pub fn views() -> Vec<Box<dyn BlincFormView>> {
    crate::standard()
        .packages()
        .map(ComponentPackage::view)
        .collect()
}

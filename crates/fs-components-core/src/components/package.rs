//! What one component crate brings to the registry.
//!
//! Pattern: Abstract Factory – one object per component crate that makes its view; the registry never names a component crate.

use fs_kernel_components::Component;

use crate::form_view::BlincFormView;

/// Pattern: Abstract Factory – one object per component crate: the widget it is (the [`Component`] it extends) and the view that
/// draws it. Its sheet and its words are not part of it yet (no shared type; card in `CHECKLIST.md`). The widget a package names
/// must be the widget its view names: the host asks the package for the view of that widget.
pub trait ComponentPackage: Component + Send + Sync {
    /// The view of the component. Asked when the host draws, so a package may make it fresh each time.
    fn view(&self) -> Box<dyn BlincFormView>;
}

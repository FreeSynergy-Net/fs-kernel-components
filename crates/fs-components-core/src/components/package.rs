//! What one component crate brings to the registry.
//!
//! Pattern: Abstract Factory – one object per component crate that makes its view; the registry never names a component crate.

use crate::form_view::BlincFormView;

use super::WidgetName;

/// Pattern: Abstract Factory – one object per component crate: the widget it is and the view that draws it. Its sheet and its words
/// are not part of it yet (no shared type; card in `CHECKLIST.md`), they come as defaults that say "none" when the types exist.
pub trait ComponentPackage: Send + Sync {
    /// The widget this package draws: the key `widget` of its block in the contract. It must be the widget its view names.
    fn widget(&self) -> WidgetName;

    /// The view of the component. The registry asks ONCE, at registration.
    fn view(&self) -> Box<dyn BlincFormView>;
}

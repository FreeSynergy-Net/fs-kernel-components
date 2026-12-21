//! What one component crate brings to the registry.
//!
//! Pattern: Abstract Factory – one object per component crate that makes its view; the registry never names a component crate.

use fs_kernel_components::Component;

use super::{StyleSheet, WordKey};
use crate::form_view::BlincFormView;

/// Pattern: Abstract Factory – one object per component crate: the widget it is (the [`Component`] it extends), the view that
/// draws it, and optionally its style sheet and the keys of the words it asks for. The widget a package names
/// must be the widget its view names: the host asks the package for the view of that widget.
pub trait ComponentPackage: Component + Send + Sync {
    /// The view of the component. Asked when the host draws, so a package may make it fresh each time.
    fn view(&self) -> Box<dyn BlincFormView>;

    /// The style sheet the package ships; `None` = it brings none (the theme covers it).
    fn sheet(&self) -> Option<&StyleSheet> {
        None
    }

    /// The keys of the words the package asks the host for; empty = it asks for none.
    fn words(&self) -> &[WordKey] {
        &[]
    }
}

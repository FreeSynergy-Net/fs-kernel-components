//! What a registry needs to know of a package.
//!
//! Pattern: Strategy – the one question the registry asks a package: which widget do you draw?

use std::sync::Arc;

use super::WidgetName;

/// Pattern: Strategy – a package the registry can hold. Everything else a package brings (a view, a sheet, words) belongs to the
/// crate that defines the package type; the registry only needs its widget.
pub trait Component {
    /// The widget this package draws: the key `widget` of its block in the contract.
    fn widget(&self) -> WidgetName;
}

/// Pattern: Strategy (delegation) – a shared package says what the package says.
impl<T: Component + ?Sized> Component for Arc<T> {
    fn widget(&self) -> WidgetName {
        (**self).widget()
    }
}

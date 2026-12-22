//! The package of the map: the widget `map` as a [`ComponentPackage`].
//!
//! Pattern: Abstract Factory – the package is the factory of the view of the widget `map`, as every component package is; the
//! registry never names this crate. Nothing is registered in a global list: a host takes [`package`] and puts it in its registry.

use fs_components_core::components::{Component, ComponentPackage, WidgetName};
use fs_components_core::form_view::BlincFormView;
use fs_kernel_types::CheckedName;

use crate::package_view::{MapFormView, WIDGET};

/// The package of the widget `map` (Abstract Factory of [`MapFormView`]).
#[derive(Clone, Debug)]
pub struct MapPackage {
    widget: WidgetName,
}

/// The package of the map.
///
/// # Panics
/// Never: the widget name is a fixed, valid word.
#[must_use]
pub fn package() -> MapPackage {
    MapPackage {
        widget: WidgetName::parse(WIDGET).expect("a fixed, valid widget name"),
    }
}

impl Component for MapPackage {
    fn widget(&self) -> WidgetName {
        self.widget.clone()
    }
}

impl ComponentPackage for MapPackage {
    fn view(&self) -> Box<dyn BlincFormView> {
        Box::new(MapFormView)
    }
}

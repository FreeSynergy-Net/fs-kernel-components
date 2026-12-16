//! The package of one compiled-in view.
//!
//! Pattern: Adapter (instance) – a view that exists as a factory function becomes a [`ComponentPackage`]; the widget is what the
//! view says, so nothing is written twice (block -> widget stays catalog data). Chosen over one impl per component crate: one small
//! adapter here is one edit, instead of eight crates getting a dependency and a type each.

use fs_components_core::components::{Component, ComponentPackage, WidgetName};
use fs_components_core::form_view::BlincFormView;
use fs_types::{CheckedName, TypeProblem};

/// Pattern: Adapter (instance) – a compiled-in view as a package.
pub(crate) struct LinkedPackage {
    widget: WidgetName,
    make: fn() -> Box<dyn BlincFormView>,
}

impl LinkedPackage {
    /// The package of the view `make` builds.
    ///
    /// # Errors
    /// `TypeProblem`: the view names a widget that is not a name.
    pub(crate) fn of(make: fn() -> Box<dyn BlincFormView>) -> Result<Self, TypeProblem> {
        let widget = WidgetName::parse(make().widget())?;
        Ok(Self { widget, make })
    }
}

impl Component for LinkedPackage {
    fn widget(&self) -> WidgetName {
        self.widget.clone()
    }
}

impl ComponentPackage for LinkedPackage {
    fn view(&self) -> Box<dyn BlincFormView> {
        (self.make)()
    }
}

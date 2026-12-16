//! The Blinc half of the component registry: a package makes the view of its widget, the registry hands out the package, the
//! kit is green over the linked source. The std-only rules (duplicates, unknown = None) are tested in `fs-kernel-components`.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_core::components::{
    Component, ComponentPackage, ComponentRegistry, LinkedComponents, PackageSource, WidgetName,
    check_component_registry,
};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincFormView, BlincMounted, DrawCtx, FormView, Mounted};
use fs_types::CheckedName;

struct Nothing;

impl Mounted for Nothing {
    fn refresh(&self, _input: FormInput) {}
}

impl BlincMounted for Nothing {
    fn build(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}

struct View(&'static str);

impl FormView for View {
    fn widget(&self) -> &'static str {
        self.0
    }
}

impl BlincFormView for View {
    fn mount(&self, _input: FormInput, _ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(Nothing)
    }
}

struct Package(&'static str);

impl Component for Package {
    fn widget(&self) -> WidgetName {
        WidgetName::parse(self.0).expect("a widget name")
    }
}

impl ComponentPackage for Package {
    fn view(&self) -> Box<dyn BlincFormView> {
        Box::new(View(self.0))
    }
}

fn linked(names: &[&'static str]) -> LinkedComponents {
    LinkedComponents::new(
        names
            .iter()
            .map(|n| Arc::new(Package(n)) as Arc<dyn ComponentPackage>)
            .collect(),
    )
}

#[test]
fn the_registry_hands_out_the_package_and_the_package_makes_the_view_of_its_widget() {
    let registry =
        ComponentRegistry::from_sources(&[&linked(&["Table", "Kanban"]) as &PackageSource])
            .expect("fills");
    let widget = WidgetName::parse("Table").expect("a name");
    let view = registry.package_of(&widget).expect("a package").view();
    assert_eq!(view.widget(), "Table");
    assert_eq!(registry.packages().count(), 2);
}

#[test]
fn the_kit_is_green_for_the_linked_source() {
    assert_eq!(
        check_component_registry(&linked(&["Table", "Kanban"])),
        Vec::new()
    );
}

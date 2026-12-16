//! The component registry: duplicates refused, unknown widget = no view, a package and its view agree, the kit is green.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_core::components::{
    ComponentFault, ComponentPackage, ComponentRefused, ComponentRegistry, ComponentSource,
    LinkedComponents, WidgetName, check_component_registry,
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

/// A package naming `package` whose view names `view`.
struct Package {
    package: &'static str,
    view: &'static str,
}

impl ComponentPackage for Package {
    fn widget(&self) -> WidgetName {
        WidgetName::parse(self.package).expect("a widget name")
    }

    fn view(&self) -> Box<dyn BlincFormView> {
        Box::new(View(self.view))
    }
}

fn package(name: &'static str) -> Arc<dyn ComponentPackage> {
    Arc::new(Package {
        package: name,
        view: name,
    })
}

fn source(names: &[&'static str]) -> LinkedComponents {
    LinkedComponents::new(names.iter().map(|n| package(n)).collect())
}

fn name(text: &str) -> WidgetName {
    WidgetName::parse(text).expect("a widget name")
}

#[test]
fn a_source_fills_the_registry_and_the_view_is_found_by_its_widget() {
    let registry =
        ComponentRegistry::from_sources(&[&source(&["Table", "Kanban"])]).expect("fills");
    assert_eq!(registry.len(), 2);
    assert_eq!(
        registry.view_of(&name("Table")).map(FormView::widget),
        Some("Table")
    );
    assert!(registry.package_of(&name("Kanban")).is_some());
}

#[test]
fn two_sources_with_the_same_widget_are_refused_never_last_wins() {
    let err =
        ComponentRegistry::from_sources(&[&source(&["Table"]), &source(&["Kanban", "Table"])])
            .err()
            .expect("refused");
    assert_eq!(err, ComponentRefused::Taken(name("Table")));
}

#[test]
fn a_refused_source_leaves_the_registry_as_it_was() {
    let mut registry = ComponentRegistry::new();
    registry.fill(&source(&["Table"])).expect("fills");
    assert!(registry.fill(&source(&["Kanban", "Table"])).is_err());
    assert_eq!(registry.len(), 1);
    assert!(registry.view_of(&name("Kanban")).is_none());
}

#[test]
fn a_source_naming_a_widget_twice_is_refused() {
    let err = ComponentRegistry::from_sources(&[&source(&["Table", "Table"])])
        .err()
        .expect("refused");
    assert_eq!(err, ComponentRefused::Taken(name("Table")));
}

#[test]
fn an_unknown_widget_has_no_view_and_no_other_view_stands_in() {
    let registry = ComponentRegistry::from_sources(&[&source(&["Table"])]).expect("fills");
    assert!(registry.view_of(&name("Gantt")).is_none());
    assert!(registry.package_of(&name("Gantt")).is_none());
    assert!(ComponentRegistry::new().view_of(&name("Table")).is_none());
}

#[test]
fn a_package_and_its_view_must_name_the_same_widget() {
    let wrong = LinkedComponents::new(vec![Arc::new(Package {
        package: "Table",
        view: "Grid",
    })]);
    let err = ComponentRegistry::from_sources(&[&wrong])
        .err()
        .expect("refused");
    assert!(matches!(err, ComponentRefused::Mismatch { .. }), "{err}");
}

#[test]
fn a_widget_name_keeps_its_case_and_refuses_bad_text() {
    assert_eq!(name("CodeEditor").as_str(), "CodeEditor");
    assert!(WidgetName::parse("").is_err());
    assert!(WidgetName::parse("two words").is_err());
    assert!(WidgetName::parse("1st").is_err());
}

#[test]
fn the_kit_is_green_for_a_good_source_and_red_for_a_mismatch() {
    assert_eq!(
        check_component_registry(&source(&["Table", "Kanban"])),
        Vec::new()
    );
    let wrong = LinkedComponents::new(vec![Arc::new(Package {
        package: "Table",
        view: "Grid",
    })]);
    let faults = check_component_registry(&wrong);
    assert!(matches!(faults.as_slice(), [ComponentFault::Refused(_)]));
}

#[test]
fn the_kit_runs_over_any_source_kind() {
    struct Empty;
    impl ComponentSource for Empty {
        fn packages(&self) -> Vec<Arc<dyn ComponentPackage>> {
            Vec::new()
        }
    }
    assert_eq!(check_component_registry(&Empty), Vec::new());
}

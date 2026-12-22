//! The component registry over a plain package type: duplicates refused, unknown = None, the kit is green. No toolkit needed.

use std::sync::Arc;

use fs_kernel_components::{
    Component, ComponentFault, ComponentRefused, ComponentRegistry, ComponentSource, WidgetName,
    check_component_registry,
};
use fs_kernel_types::CheckedName;

#[derive(Debug, PartialEq)]
struct Package(&'static str);

impl Component for Package {
    fn widget(&self) -> WidgetName {
        WidgetName::parse(self.0).expect("a widget name")
    }
}

struct Source(Vec<&'static str>);

impl ComponentSource<Package> for Source {
    fn packages(&self) -> Vec<Package> {
        self.0.iter().map(|n| Package(n)).collect()
    }
}

fn source(names: &[&'static str]) -> Source {
    Source(names.to_vec())
}

fn name(text: &str) -> WidgetName {
    WidgetName::parse(text).expect("a widget name")
}

#[test]
fn a_source_fills_the_registry_and_the_package_is_found_by_its_widget() {
    let registry =
        ComponentRegistry::from_sources(&[&source(&["Table", "Kanban"])]).expect("fills");
    assert_eq!(registry.len(), 2);
    assert!(!registry.is_empty());
    assert_eq!(registry.package_of(&name("Table")), Some(&Package("Table")));
    let widgets: Vec<&str> = registry.widgets().map(CheckedName::as_str).collect();
    assert_eq!(widgets, ["Kanban", "Table"]);
    assert_eq!(registry.packages().count(), 2);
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
    assert!(registry.package_of(&name("Kanban")).is_none());
}

#[test]
fn a_source_naming_a_widget_twice_is_refused() {
    let err = ComponentRegistry::from_sources(&[&source(&["Table", "Table"])])
        .err()
        .expect("refused");
    assert_eq!(err, ComponentRefused::Taken(name("Table")));
}

#[test]
fn an_unknown_widget_has_no_package_and_no_other_stands_in() {
    let registry = ComponentRegistry::from_sources(&[&source(&["Table"])]).expect("fills");
    assert!(registry.package_of(&name("Gantt")).is_none());
    assert!(
        ComponentRegistry::<Package>::new()
            .package_of(&name("Table"))
            .is_none()
    );
}

#[test]
fn a_widget_name_keeps_its_case_and_refuses_bad_text() {
    assert_eq!(name("CodeEditor").as_str(), "CodeEditor");
    assert_eq!(name("CodeEditor").to_string(), "CodeEditor");
    assert!(WidgetName::parse("").is_err());
    assert!(WidgetName::parse("two words").is_err());
    assert!(WidgetName::parse("1st").is_err());
}

#[test]
fn a_shared_package_says_what_the_package_says() {
    let shared: Arc<Package> = Arc::new(Package("Table"));
    assert_eq!(shared.widget(), name("Table"));
}

#[test]
fn the_kit_is_green_for_a_good_source_and_for_an_empty_one() {
    assert_eq!(
        check_component_registry(&source(&["Table", "Kanban"])),
        Vec::new()
    );
    assert_eq!(check_component_registry(&source(&[])), Vec::new());
}

#[test]
fn the_kit_is_red_for_a_source_that_names_a_widget_twice() {
    let faults = check_component_registry(&source(&["Table", "Table"]));
    assert_eq!(
        faults,
        [ComponentFault::Refused(ComponentRefused::Taken(name(
            "Table"
        )))]
    );
}

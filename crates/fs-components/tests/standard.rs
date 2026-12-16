//! The standard registry: the compiled-in views as packages, the same set as the old list, found by their widget.
#![cfg(feature = "views")]

use std::collections::BTreeSet;

use fs_components::{linked, standard};
use fs_components_core::components::{
    Component, ComponentSource, WidgetName, check_component_registry,
};
use fs_types::CheckedName;

#[test]
#[allow(deprecated)]
fn standard_holds_the_same_widgets_as_the_deprecated_list() {
    let old: BTreeSet<String> = fs_components::views()
        .iter()
        .map(|v| v.widget().to_owned())
        .collect();
    let new: BTreeSet<String> = standard()
        .widgets()
        .map(|w| w.as_str().to_owned())
        .collect();
    assert_eq!(old.len(), 23);
    assert_eq!(new, old);
}

#[test]
#[allow(deprecated)]
fn the_deprecated_list_keeps_the_order_of_the_linked_list() {
    let old: Vec<String> = fs_components::views()
        .iter()
        .map(|v| v.widget().to_owned())
        .collect();
    let linked: Vec<String> = linked()
        .packages()
        .iter()
        .map(|p| p.widget().as_str().to_owned())
        .collect();
    assert_eq!(old, linked);
}

#[test]
fn every_widget_of_standard_is_found_with_a_view_that_names_it() {
    let registry = standard();
    for widget in registry.widgets() {
        let package = registry.package_of(widget).expect("a package");
        assert_eq!(package.widget(), *widget);
        assert_eq!(package.view().widget(), widget.as_str());
    }
}

#[test]
fn a_widget_nobody_brings_has_no_package() {
    let nobody = WidgetName::parse("NoSuchWidget").expect("a name");
    assert!(standard().package_of(&nobody).is_none());
}

#[test]
fn the_kit_is_green_for_the_linked_source() {
    assert_eq!(check_component_registry(&linked()), Vec::new());
}

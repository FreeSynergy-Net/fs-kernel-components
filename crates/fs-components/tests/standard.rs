//! The standard registry: the compiled-in views as packages, the same set as the old list, found by their widget.
#![cfg(feature = "views")]

use std::collections::BTreeSet;

use fs_components::{linked, standard};
use fs_components_core::components::{WidgetName, check_component_registry};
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
    assert_eq!(old.len(), 19);
    assert_eq!(new, old);
}

#[test]
fn every_widget_of_standard_is_found_with_a_view_that_names_it() {
    let registry = standard();
    for widget in registry.widgets() {
        let view = registry.view_of(widget).expect("a view");
        assert_eq!(view.widget(), widget.as_str());
        assert!(registry.package_of(widget).is_some());
    }
}

#[test]
fn a_widget_nobody_brings_has_no_view() {
    let nobody = WidgetName::parse("NoSuchWidget").expect("a name");
    assert!(standard().view_of(&nobody).is_none());
}

#[test]
fn the_kit_is_green_for_the_linked_source() {
    assert_eq!(check_component_registry(&linked()), Vec::new());
}

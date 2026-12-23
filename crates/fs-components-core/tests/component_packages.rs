//! The Blinc half of the component registry: a package makes the view of its widget, the registry hands out the package, the
//! kit is green over the linked source. The std-only rules (duplicates, unknown = None) are tested in `fs-kernel-components`.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_core::components::{
    Component, ComponentPackage, ComponentRegistry, LinkedComponents, PackageAssets, PackageSource,
    StyleSheet, WidgetName, WordKey, check_component_registry,
};
use fs_components_core::{form_view::BlincFormView, form_view::BlincMounted};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, FormView, Mounted};
use fs_kernel_types::CheckedName;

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

/// A package that ships a sheet and words (the default ones ship none).
struct Rich(&'static str, StyleSheet, Vec<WordKey>);

impl Component for Rich {
    fn widget(&self) -> WidgetName {
        WidgetName::parse(self.0).expect("a widget name")
    }
}

impl ComponentPackage for Rich {
    fn view(&self) -> Box<dyn BlincFormView> {
        Box::new(View(self.0))
    }
    fn sheet(&self) -> Option<&StyleSheet> {
        Some(&self.1)
    }
    fn words(&self) -> &[WordKey] {
        &self.2
    }
}

#[test]
fn a_package_ships_no_sheet_and_no_words_by_default() {
    let p = Package("Table");
    assert!(p.sheet().is_none());
    assert_eq!(p.words(), []);
}

#[test]
fn the_registry_hands_out_each_sheet_once_and_the_words_of_every_package() {
    let rich = |w: &'static str, css: &str, keys: &[&str]| {
        Arc::new(Rich(
            w,
            StyleSheet::new(css),
            keys.iter().map(|k| WordKey::new(*k)).collect(),
        )) as Arc<dyn ComponentPackage>
    };
    let source = LinkedComponents::new(vec![
        rich("Alpha", ".a {}", &["a.one", "shared.key"]),
        rich("Beta", ".b {}", &["shared.key"]),
        rich("Gamma", ".a {}", &[]),
        Arc::new(Package("Plain")) as Arc<dyn ComponentPackage>,
    ]);
    let registry = ComponentRegistry::from_sources(&[&source as &PackageSource]).expect("fills");
    let name = |n: &str| WidgetName::parse(n).expect("a name");
    let sheets = registry.sheets_of(&[
        name("Beta"),
        name("Alpha"),
        name("Gamma"),
        name("Plain"),
        name("Nope"),
    ]);
    let css: Vec<&str> = sheets.iter().map(|s| s.css()).collect();
    assert_eq!(
        css,
        [".a {}", ".b {}"],
        "each once, registry order, none for plain or unknown"
    );
    let keys: Vec<&str> = registry.word_keys().iter().map(|k| k.as_str()).collect();
    assert_eq!(keys, ["a.one", "shared.key"]);
}

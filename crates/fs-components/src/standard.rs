//! The standard registry: the components this build links.
//!
//! Pattern: Registry (composition root) – the ONE place that names the compiled-in views, as packages of a `LinkedComponents`
//! source; a host asks the registry it is given, it keeps no list of its own.

use std::sync::Arc;

use fs_components_core::components::{
    Component, ComponentPackage, ComponentRegistry, LinkedComponents, PackageSource, StyleSheet,
    WordKey,
};
use fs_components_core::form_view::BlincFormView;
use fs_kernel_types::CheckedName;

use crate::linked_package::LinkedPackage;

/// One line per component that draws a form (Blinc family): how its view is made.
const LINKED: [fn() -> Box<dyn BlincFormView>; 25] = [
    || Box::new(fs_components_kanban::View),
    || Box::new(fs_components_workbenches::people::View),
    || Box::new(fs_components_workbenches::code_editor::View),
    || Box::new(fs_components_widgets::field_card::form_view::View),
    || Box::new(fs_components_widgets::detail_page::form_view::View),
    || Box::new(fs_components_widgets::tile_grid::form_view::View),
    || Box::new(fs_components_widgets::lightbox::form_view::View),
    || Box::new(fs_components_widgets::picture_view::form_view::View),
    || Box::new(fs_components_widgets::message_thread::form_view::View),
    || Box::new(fs_components_lists::tree_view::form_view::View),
    || Box::new(fs_components_lists::table::form_view::View),
    || Box::new(fs_components_lists::grid::form_view::View),
    || Box::new(fs_components_lists::row_table::form_view::View::default()),
    || Box::new(fs_components_lists::grid_table::form_view::View),
    || Box::new(fs_components_lists::list::form_view::View::default()),
    || Box::new(fs_components_calendar_grid::form_view::View),
    || Box::new(fs_components_widgets::tabs::form_view::View),
    || Box::new(fs_components_widgets::toolbar::form_view::View),
    || Box::new(fs_components_widgets::plan::form_view::View),
    || Box::new(fs_components_widgets::quick_add::form_view::View),
    || Box::new(fs_components_widgets::select::form_view::View::default()),
    || Box::new(fs_components_timeline::form_view::View),
    || Box::new(fs_components_app::FieldGroupsView),
    || Box::new(fs_components_canvas_blinc::form_view::View),
    || Box::new(fs_components_widgets::breadcrumb::form_view::View),
];

/// The sheet and the words a compiled-in component ships, by the widget its view names (the one place that says which do).
fn assets_of(package: LinkedPackage) -> LinkedPackage {
    let widget = package.widget();
    match widget.as_str() {
        fs_components_kanban::WIDGET => package
            .with_sheet(StyleSheet::new(fs_components_kanban::styles()))
            .with_words(
                fs_components_kanban::WORD_KEYS
                    .iter()
                    .map(|k| WordKey::new(*k))
                    .collect(),
            ),
        fs_components_widgets::detail_page::form_view::WIDGET => package.with_sheet(
            StyleSheet::new(fs_components_styles::styles::craft_sheet::SHEET),
        ),
        _ => package,
    }
}

/// The source of the components compiled in: the one list, as packages.
///
/// # Panics
/// Never in a built tree: a view whose widget is not a name is a mistake of this list, and `tests/standard.rs` holds it sound.
#[must_use]
pub fn linked() -> LinkedComponents {
    let packages: Vec<Arc<dyn ComponentPackage>> = LINKED
        .iter()
        .map(|make| {
            let package = LinkedPackage::of(*make).expect("a linked view names its widget");
            let package = assets_of(package);
            Arc::new(package) as Arc<dyn ComponentPackage>
        })
        .collect();
    LinkedComponents::new(packages)
}

/// The registry of the components compiled in, filled through the source [`linked`].
///
/// # Panics
/// Never in a built tree: two views of one widget is a mistake of the list, and `tests/standard.rs` holds it sound.
#[must_use]
pub fn standard() -> ComponentRegistry {
    ComponentRegistry::from_sources(&[&linked() as &PackageSource])
        .expect("the linked views name one widget each")
}

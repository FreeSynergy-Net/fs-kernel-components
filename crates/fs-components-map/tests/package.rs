//! The package of the widget `map`: the kit is green, a host with no source gets the notice (and the markers), a source given
//! through `MapPackage::with_tiles` + `DrawCtx::with_drive` reaches the surface, the two language files are a pair.
//!
//! Pattern: none (tests). The source is the scripted one of `loading_support`; the host runs the futures when the test says so.

mod common;
mod loading_support;

use std::sync::Arc;

use common::{layout, serial};
use fs_components_core::components::{Component, ComponentPackage, LinkedComponents, WidgetName};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_view::{DrawCtx, PlaceInfo};
use fs_components_form::load_state::Load;
use fs_components_map::tile_port::{NoTilePort, TilePort};
use fs_components_map::{MapPackage, TEXTS, package};
use fs_components_styles::StyleId;
use fs_kernel_components::check_component_registry;
use fs_kernel_types::CheckedName;
use fs_kernel_words::Locale;
use fs_tiles::TileSource;
use loading_support::{ManualDrive, Mode, Scripted, run_all};

const W: f32 = 400.0;
const H: f32 = 300.0;

fn input() -> FormInput {
    FormInput {
        form: "map@1.0.0".to_owned(),
        rows: vec![FormRow::of(
            "bern",
            &[("lon", "7.44"), ("lat", "46.95"), ("label", "Bern")],
        )],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx() -> DrawCtx {
    DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(fs_components_form::form_write::NoWrite),
        Arc::new(input),
    )
}

/// The port of a host that has one source.
struct One(Arc<dyn TileSource>);
impl TilePort for One {
    fn source(&self) -> Option<Arc<dyn TileSource>> {
        Some(Arc::clone(&self.0))
    }
}

fn texts(ctx: DrawCtx) -> Vec<String> {
    texts_of(&package(), ctx)
}

fn texts_of(package: &MapPackage, ctx: DrawCtx) -> Vec<String> {
    let mounted = package.view().mount(input(), ctx);
    layout(mounted.build(W, H), W, H)
        .text_elements()
        .into_iter()
        .map(|(t, _)| t.content)
        .collect()
}

#[test]
fn the_package_is_the_widget_map_and_the_kit_is_green() {
    let linked = LinkedComponents::new(vec![Arc::new(package()) as Arc<dyn ComponentPackage>]);
    assert_eq!(check_component_registry(&linked), Vec::new());
    assert_eq!(package().widget(), WidgetName::parse("map").unwrap());
}

#[test]
fn a_host_with_no_source_gets_the_notice() {
    let _g = serial();
    assert!(NoTilePort.source().is_none());
    let said = texts(ctx());
    assert!(
        said.iter().any(|t| t == "No map source is set."),
        "the notice is missing: {said:?}"
    );
}

#[test]
fn a_source_given_through_the_package_reaches_the_surface_and_says_no_notice() {
    let _g = serial();
    let source = Scripted::new(Mode::Answer);
    let given = ctx().with_drive(Arc::new(ManualDrive));
    let said = texts_of(&package().with_tiles(Arc::new(One(source.clone()))), given);
    assert!(
        !said.iter().any(|t| t == "No map source is set."),
        "{said:?}"
    );
    run_all();
    assert!(source.asked() > 0, "the surface asked the given source");
}

#[test]
fn the_two_language_files_are_a_pair_and_say_the_notice() {
    assert_eq!(fs_kernel_mf2::check_pairs(TEXTS), Vec::<String>::new());
    for source in TEXTS {
        assert!(
            source
                .text
                .lines()
                .any(|l| l.starts_with("map.no-source = ")),
            "{}: no sentence",
            source.language
        );
    }
}

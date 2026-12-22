//! `picture-view`: ONE picture from the channel `media` (a content reference the host resolves), its title, caption, licence and mark.
//!
//! Tests: the view mounted over a `FormInput`, laid out offscreen; the tree is looked at (image elements, texts, marks), the host's
//! accessor is a fake that records what it was asked.
//!
//! Mutants (each must turn a test red):
//! - the bytes are not drawn (the stage keeps the sentence)                    -> `bytes_present_draw_the_picture_and_the_title`
//! - the title is left out                                                     -> `bytes_present_draw_the_picture_and_the_title`
//! - no media bound: a placeholder image is drawn                              -> `no_media_says_the_word_and_draws_no_image`
//! - a reference with no bytes is shown like "nothing bound"                   -> `a_reference_the_host_cannot_resolve_says_so`
//! - the check of the bytes (`is_picture`) or the media type is dropped        -> `content_that_is_no_picture_is_not_drawn`
//! - the block asks the host for something other than the reference of `media` -> `the_host_is_asked_only_for_the_reference`
//! - the caption or the licence is drawn when the record has none, or left out -> `caption_and_licence_are_text_beside_the_picture`
//! - the title is drawn without the mark of the record, also with no picture   -> `the_mark_stands_beside_the_title_with_or_without_a_picture`
//! - a word is missing in German                                               -> `the_words_come_in_both_languages`

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::prelude::RenderTree;
use blinc_layout::renderer::ElementType;
use blinc_layout::tree::LayoutNodeId;
use common::{layout, serial};
use fs_components_core::contents::Contents;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{BlincFormView, DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::picture_view::form_view::View;
use fs_components_widgets::picture_view::{KEYS, Reading, Shown, TEXTS, pairs_missing};
use fs_components_words::Locale;

/// A host whose accessor knows one reference and records every question.
#[derive(Debug, Default)]
struct Host {
    bytes: Vec<u8>,
    asked: Mutex<Vec<String>>,
}

impl Contents for Host {
    fn content(&self, reference: &str) -> Option<Vec<u8>> {
        self.asked.lock().unwrap().push(reference.to_owned());
        (reference == "ref-1").then(|| self.bytes.clone())
    }
}

fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(4, 2, image::Rgba([200, 30, 30, 255]))
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a png");
    out.into_inner()
}

fn input(pairs: &[(&str, &str)]) -> FormInput {
    FormInput {
        form: "single-record@1.2.0".to_owned(),
        rows: vec![FormRow::of("urn:x:a", pairs)],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(host: &Arc<Host>, locale: Locale) -> DrawCtx {
    let again = input(&[]);
    DrawCtx::new(
        PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        locale,
        Arc::new(NoWrite),
        Arc::new(move || again.clone()),
    )
    .with_contents(host.clone())
}

fn host(bytes: Vec<u8>) -> Arc<Host> {
    Arc::new(Host {
        bytes,
        asked: Mutex::default(),
    })
}

/// The view drawn over `data`: the laid out tree.
fn drawn(data: FormInput, host: &Arc<Host>, locale: Locale) -> RenderTree {
    let mounted = View.mount(data, ctx(host, locale));
    layout(mounted.build(600.0, 400.0), 600.0, 400.0)
}

fn walk(tree: &RenderTree, node: LayoutNodeId, f: &mut dyn FnMut(&ElementType, LayoutNodeId)) {
    if let Some(n) = tree.get_render_node(node) {
        f(&n.element_type, node);
    }
    for child in tree.layout().children(node) {
        walk(tree, child, f);
    }
}

fn images(tree: &RenderTree) -> usize {
    let mut n = 0;
    let root = tree.query_by_id("picture-view").expect("the block");
    walk(tree, root, &mut |t, _| {
        n += usize::from(matches!(t, ElementType::Image(_)))
    });
    n
}

fn texts(tree: &RenderTree) -> Vec<String> {
    let mut out = Vec::new();
    let root = tree.query_by_id("picture-view").expect("the block");
    walk(tree, root, &mut |t, _| {
        if let ElementType::Text(t) = t {
            out.push(t.content.clone());
        }
    });
    out
}

fn marks(tree: &RenderTree) -> usize {
    let registry = tree.element_registry();
    let root = tree.query_by_id("picture-view").expect("the block");
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| registry.has_class(*n, "fs-actor-mark"))
        .count()
}

#[test]
fn bytes_present_draw_the_picture_and_the_title() {
    let _one = serial();
    let h = host(png());
    let tree = drawn(
        input(&[
            ("label", "Sunset"),
            ("media", "ref-1"),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert_eq!(images(&tree), 1);
    assert!(texts(&tree).contains(&"Sunset".to_owned()));
    assert!(
        tree.query_by_id("picture-view-note").is_none(),
        "no sentence beside a picture"
    );
}

#[test]
fn no_media_says_the_word_and_draws_no_image() {
    let _one = serial();
    let h = host(png());
    let tree = drawn(input(&[("label", "Sunset")]), &h, Locale::english());
    assert_eq!(images(&tree), 0, "nothing that looks like an image");
    assert!(texts(&tree).contains(&"No picture here yet.".to_owned()));
    assert!(h.asked.lock().unwrap().is_empty(), "nothing to resolve");
}

#[test]
fn a_reference_the_host_cannot_resolve_says_so() {
    let _one = serial();
    let h = host(png());
    let tree = drawn(
        input(&[
            ("label", "Sunset"),
            ("media", "other"),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert_eq!(images(&tree), 0);
    assert!(texts(&tree).contains(&"The picture is not available.".to_owned()));
}

#[test]
fn content_that_is_no_picture_is_not_drawn() {
    let _one = serial();
    let cases = [
        (b"not a picture".to_vec(), "image/png"),
        (png(), "text/plain"),
        (png(), ""),
    ];
    for (bytes, kind) in cases {
        let h = host(bytes);
        let tree = drawn(
            input(&[("label", "x"), ("media", "ref-1"), ("media-type", kind)]),
            &h,
            Locale::english(),
        );
        assert_eq!(images(&tree), 0, "{kind}");
        assert!(
            texts(&tree).contains(&"This content cannot be shown as a picture.".to_owned()),
            "{kind}"
        );
    }
}

#[test]
fn the_host_is_asked_only_for_the_reference() {
    let _one = serial();
    let h = host(png());
    let _ = drawn(
        input(&[
            ("label", "ref-other"),
            ("description", "ref-other"),
            ("media", "ref-1"),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert_eq!(*h.asked.lock().unwrap(), ["ref-1"]);
}

#[test]
fn caption_and_licence_are_text_beside_the_picture() {
    let _one = serial();
    let h = host(png());
    let base = [
        ("label", "Sunset"),
        ("media", "ref-1"),
        ("media-type", "image/png"),
    ];
    let plain = drawn(input(&base), &h, Locale::english());
    assert!(plain.query_by_id("picture-view-caption").is_none());
    assert!(plain.query_by_id("picture-view-licence").is_none());

    let mut with = base.to_vec();
    with.extend([
        ("description", "Red sun over the sea"),
        ("licence", "CC-BY-4.0"),
    ]);
    let tree = drawn(input(&with), &h, Locale::english());
    let said = texts(&tree);
    assert!(said.contains(&"Red sun over the sea".to_owned()));
    assert!(said.contains(&"Licence".to_owned()) && said.contains(&"CC-BY-4.0".to_owned()));
    assert_eq!(
        images(&tree),
        1,
        "the words are text, not part of the picture"
    );

    // a record that keeps the licence among its generic fields
    let mut data = input(&base);
    data.rows[0] = data.rows[0]
        .clone()
        .with_values("fields", &[("licence", "CC0")]);
    assert!(texts(&drawn(data, &h, Locale::english())).contains(&"CC0".to_owned()));
}

#[test]
fn the_mark_stands_beside_the_title_with_or_without_a_picture() {
    let _one = serial();
    let h = host(png());
    let with_picture = [
        ("label", "Made"),
        ("mark", "core.ai"),
        ("media", "ref-1"),
        ("media-type", "image/png"),
    ];
    assert_eq!(
        marks(&drawn(input(&with_picture), &h, Locale::english())),
        1
    );
    assert_eq!(
        marks(&drawn(
            input(&[("label", "Made"), ("mark", "core.ai")]),
            &h,
            Locale::english()
        )),
        1
    );
    assert_eq!(
        marks(&drawn(
            input(&[("label", "Made"), ("mark", "")]),
            &h,
            Locale::english()
        )),
        0
    );
}

#[test]
fn the_words_come_in_both_languages() {
    let _one = serial();
    assert!(pairs_missing().is_empty(), "{:?}", pairs_missing());
    assert_eq!(TEXTS.len(), 2);
    let h = host(png());
    let tree = drawn(
        input(&[("label", "x")]),
        &h,
        Locale::parse("de").expect("de"),
    );
    assert!(texts(&tree).contains(&"Noch kein Bild hier.".to_owned()));
    for key in KEYS {
        for source in TEXTS {
            assert!(
                source.text.contains(&format!("{key} =")),
                "{key} in {}",
                source.language
            );
        }
    }
}

#[test]
fn a_source_still_being_read_is_busy_and_a_failed_read_is_nothing() {
    let _one = serial();
    let h = host(png());
    let mut data = input(&[]);
    data.rows.clear();
    data.load = Load::Loading;
    assert_eq!(
        Reading::of(&data, &ctx(&h, Locale::english())).shown,
        Shown::Busy
    );
    data.load = Load::Empty;
    assert_eq!(
        Reading::of(&data, &ctx(&h, Locale::english())).shown,
        Shown::Nothing
    );
}

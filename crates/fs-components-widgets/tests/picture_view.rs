//! `picture-view`: ONE picture from the channel `media` (a content reference the host resolves), its title, caption, licence and mark.
//!
//! Tests: the view mounted over a `FormInput`, laid out offscreen; the tree is looked at (image elements, texts, marks), the host's
//! accessor is a fake that records what it was asked (`picture_support`).
//!
//! Mutants (each must turn a test red):
//! - the bytes are not drawn (the stage keeps the sentence)                    -> `bytes_present_draw_the_picture_and_the_title`
//! - the title is left out                                                     -> `bytes_present_draw_the_picture_and_the_title`
//! - no media bound: a placeholder image is drawn                              -> `no_media_says_the_word_and_draws_no_image`
//! - a reference with no bytes is shown like "nothing bound"                   -> `a_reference_the_host_cannot_resolve_says_so`
//! - the check of the bytes (`sniff::shown`) or the media type is dropped      -> `content_that_is_no_picture_is_not_drawn` (the limits and formats: `picture_limits.rs`; the sentences: `picture_outcomes.rs`)
//! - the block asks the host for something other than the reference of `media` -> `the_host_is_asked_only_for_the_reference`
//! - the caption or the licence is drawn when the record has none, or left out -> `caption_and_licence_are_text_beside_the_picture`
//! - the title is drawn without the mark of the record, also with no picture   -> `the_mark_stands_beside_the_title_with_or_without_a_picture`
//! - a word is missing in German                                               -> `the_words_come_in_both_languages`

mod common;
mod picture_support;

use common::serial;
use fs_components_core::states::Load;
use fs_components_widgets::picture_view::{KEYS, Reading, Shown, TEXTS, pairs_missing};
use fs_components_words::Locale;
use picture_support::{KNOWN, ctx, drawn, host, images, input, marks, png, texts};

#[test]
fn bytes_present_draw_the_picture_and_the_title() {
    let _one = serial();
    let h = host(png());
    let tree = drawn(
        input(&[
            ("label", "Sunset"),
            ("media", KNOWN),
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
            ("media", "urn:x:other"),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert_eq!(images(&tree), 0);
    assert!(texts(&tree).contains(&"There is no picture for this entry.".to_owned()));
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
            input(&[("label", "x"), ("media", KNOWN), ("media-type", kind)]),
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
            ("label", "urn:x:ref-other"),
            ("description", "urn:x:ref-other"),
            ("media", KNOWN),
            ("media-type", "image/png"),
        ]),
        &h,
        Locale::english(),
    );
    assert_eq!(*h.asked.lock().unwrap(), [KNOWN]);
}

#[test]
fn caption_and_licence_are_text_beside_the_picture() {
    let _one = serial();
    let h = host(png());
    let base = [
        ("label", "Sunset"),
        ("media", KNOWN),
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
        ("media", KNOWN),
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

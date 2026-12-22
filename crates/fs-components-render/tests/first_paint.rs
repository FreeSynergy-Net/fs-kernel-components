//! The faces of the first frame are final before it: every weight the UI draws is already resolved when the first frame starts, the
//! first event (a pointer move that makes the toolkit scan the system fonts) changes none of them, a selected row (weight 600) and
//! a header (700) differ from normal text (400) by weight only, in the SAME family and never in a Black face, and a text measures
//! the same before and after the first event.
//!
//! One test body: the font registry is process wide and the order of the lookups is the point.

use blinc_layout::text_measure::{TextLayoutOptions, TextMeasurer};
use blinc_layout::text_measurer::FontTextMeasurer;
use blinc_text::{FontFace, GenericFont, global_font_registry};
use fs_components_render::{
    family_base, first_paint_weights, register_fonts, use_style, window_stack,
};
use fs_components_styles::StyleId;

/// What identifies a face: its id, family, and the weight it is drawn at.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    id: u64,
    family: String,
    weight: f32,
}

impl Drawn {
    fn family_base(&self) -> &str {
        family_base(&self.family)
    }

    fn of(face: &FontFace) -> Self {
        Self {
            id: face.id(),
            family: face.family_name().to_owned(),
            weight: face
                .variation_weight()
                .unwrap_or_else(|| f32::from(face.weight().to_number())),
        }
    }
}

/// The face the renderer finds for `weight` WITHOUT loading anything: it only reads the cache, so `None` means "not resolved before
/// the frame".
fn cached(weight: u16) -> Option<Drawn> {
    let registry = global_font_registry();
    let registry = registry.lock().expect("registry");
    registry
        .get_cached_generic_with_style(GenericFont::System, weight, false)
        .map(|f| Drawn::of(&f))
}

fn width(text: &str, weight: u16) -> f32 {
    let measurer = FontTextMeasurer::with_shared_registry(global_font_registry());
    let options = TextLayoutOptions {
        font_weight: weight,
        ..TextLayoutOptions::new()
    };
    measurer.measure_with_options(text, 14.0, &options).width
}

/// The first event: the toolkit scans the system fonts when a lookup misses, and the window sets its fonts up again.
fn first_event() {
    let _ = global_font_registry()
        .lock()
        .expect("registry")
        .resolve_styled(Some("NoSuchFontZZ"), GenericFont::System, 400, false);
    register_fonts();
}

#[test]
fn the_faces_are_final_at_the_first_frame() {
    let weights = first_paint_weights();
    assert_eq!(weights, [400, 600, 700], "the weights the UI draws");

    // Before the first frame: the window calls register_fonts, nothing else has looked at a face.
    register_fonts();
    let at_frame_0: Vec<Drawn> = weights
        .iter()
        .map(|w| {
            cached(*w)
                .unwrap_or_else(|| panic!("weight {w} is not resolved before the first frame"))
        })
        .collect();
    let width_0 = (width("Amara Okafor", 400), width("Amara Okafor", 600));

    first_event();

    let after: Vec<Drawn> = weights
        .iter()
        .map(|w| cached(*w).expect("still resolved"))
        .collect();
    assert_eq!(
        at_frame_0, after,
        "face id, family and weight are the same at frame 0 and after the first event"
    );
    let width_1 = (width("Amara Okafor", 400), width("Amara Okafor", 600));
    assert_eq!(
        width_0, width_1,
        "the measured width does not change at the first event"
    );

    // Normal text, a selected row (600) and a header (700): one family, only the weight differs, never a heavier face than asked.
    let (normal, selected, header) = (&at_frame_0[0], &at_frame_0[1], &at_frame_0[2]);
    assert_eq!(
        normal.family_base(),
        selected.family_base(),
        "selected row: {normal:?} vs {selected:?}"
    );
    assert_eq!(
        normal.family_base(),
        header.family_base(),
        "header: {normal:?} vs {header:?}"
    );
    assert!(
        selected.weight > normal.weight,
        "{selected:?} is heavier than {normal:?}"
    );
    assert!(
        (selected.weight - 600.0).abs() <= 100.0 && selected.weight < header.weight + 1.0,
        "weight 600 is drawn as {selected:?}, not as a Black face"
    );
    assert!(
        (header.weight - 700.0).abs() <= 100.0 && header.weight < 800.0,
        "weight 700 is drawn as {header:?}"
    );
    // The measured width follows the face: the heavier face is not narrower.
    assert!(
        width_1.1 >= width_1.0,
        "a selected row is not narrower than a normal one: {width_1:?}"
    );
    one_family(&weights);

    // A style chosen after the fonts were set up brings its own stack: the window still has one family.
    for style in [StyleId::Windows, StyleId::Craft, StyleId::Admin] {
        use_style(Some(style));
        one_family(&weights);
    }
}

/// ONE family for the whole window: text with a family of its own (the theme's stack: table cells, headers) and text without one
/// (the generic `system-ui`: a detail pane body) are drawn in the same family at every weight.
fn one_family(weights: &[u16]) {
    let stack = window_stack();
    for weight in weights {
        let registry = global_font_registry();
        let mut registry = registry.lock().expect("registry");
        let with_family = registry
            .resolve_styled(Some(&stack), GenericFont::System, *weight, false)
            .map(|f| Drawn::of(&f))
            .expect("the stack resolves");
        let without = registry
            .resolve_styled(None, GenericFont::System, *weight, false)
            .map(|f| Drawn::of(&f))
            .expect("system-ui resolves");
        assert_eq!(
            with_family.family_base(),
            without.family_base(),
            "weight {weight} (stack {stack}): text with a family {with_family:?} and text without {without:?} are two families"
        );
    }
}

//! The mark of the record beside the title of the bar: drawn when the record has one, swapped when a reading changes it, there
//! while the text is locked, never taken away by typing or by the record's own data (an empty title).
//!
//! Mutants (each must turn a test red): the bar draws the plain title where `beside` stands (`the_bar_draws_the_mark_beside_the_title`,
//! `an_empty_title_and_a_locked_text_still_show_the_mark`); `load` keeps the first mark (`a_new_reading_swaps_the_mark`). Both were tried; `typing_never_touches_the_mark` guards
//! the same state and was not mutated separately.
//!
//! Pattern: Fake (a host that keeps the calls) — the wiring and the drawn bar over a fake host, without a window.

use std::sync::{Arc, Mutex, Once};

use blinc_layout::div::div;
use blinc_layout::prelude::RenderTree;
use fs_components_core::form_read::{FormInput, FormRow};

use super::draw;
use super::tests::{ctx, host, input};
use super::wiring::Wiring;

fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // other tests of this library start the same globals: only what is not there yet
        if blinc_theme::ThemeState::try_get().is_none() {
            blinc_theme::ThemeState::init(
                fs_components_render::host_theme_bundle(),
                blinc_theme::ColorScheme::Light,
            );
        }
        if !blinc_core::BlincContextState::is_initialized() {
            blinc_core::BlincContextState::init(
                blinc_core::reactive::global_graph(),
                Arc::new(Mutex::new(blinc_core::HookState::new())),
                Arc::new(std::sync::atomic::AtomicBool::new(false)),
            );
        }
        blinc_layout::init_text_measurer();
    });
}

/// The reading of one record with the title `label` and the mark `mark` (empty = none).
fn marked(label: &str, mark: &str) -> FormInput {
    let mut read = input("a", "text/plain");
    read.rows = vec![FormRow::of(
        "page-1",
        &[
            ("label", label),
            ("content", "a"),
            ("media-type", "text/plain"),
            ("mark", mark),
        ],
    )];
    read
}

fn wiring_of(allowed: bool, read: FormInput) -> Arc<Wiring> {
    let h = host(allowed);
    let now = Arc::new(Mutex::new(read.clone()));
    Arc::new(Wiring::new(read, &ctx(&h, &now)))
}

/// How many marks the drawn editor holds.
fn drawn_marks(w: &Arc<Wiring>) -> usize {
    start();
    let page = div()
        .id("page")
        .w(800.0)
        .h(600.0)
        .child(draw::build(w, 800.0, 600.0));
    let mut tree = RenderTree::from_element(&page);
    tree.compute_layout(800.0, 600.0);
    tree.process_pending_subtree_rebuilds_routed(None);
    let registry = tree.element_registry();
    let root = tree.query_by_id("page").expect("the page");
    registry
        .get_descendants(root)
        .into_iter()
        .filter(|n| registry.has_class(*n, "fs-actor-mark"))
        .count()
}

#[test]
fn the_bar_draws_the_mark_beside_the_title() {
    let ai = wiring_of(true, marked("Helper", "core.ai"));
    assert_eq!(ai.mark().expect("marked").word(), "AI");
    assert_eq!(drawn_marks(&ai), 1);
    let plain = wiring_of(true, marked("Page", ""));
    assert!(plain.mark().is_none());
    assert_eq!(drawn_marks(&plain), 0);
}

#[test]
fn a_new_reading_swaps_the_mark() {
    let w = wiring_of(true, marked("Page", "core.ai"));
    let first = w.mark().expect("marked");
    w.load(marked("Page", "not a kind!"));
    let second = w.mark().expect("still marked");
    assert_ne!(first.word(), second.word(), "the new mark replaced the old");
    assert_eq!(drawn_marks(&w), 1);
    w.load(marked("Page", ""));
    assert!(w.mark().is_none(), "a reading without a mark takes it away");
    assert_eq!(drawn_marks(&w), 0);
}

#[test]
fn typing_never_touches_the_mark() {
    let w = wiring_of(true, marked("Helper", "core.ai"));
    w.draft().editor().set("typed");
    w.typed();
    assert_eq!(w.mark().expect("marked").word(), "AI");
    assert_eq!(drawn_marks(&w), 1);
}

#[test]
fn an_empty_title_and_a_locked_text_still_show_the_mark() {
    let locked = wiring_of(false, marked("", "core.ai"));
    assert!(locked.locked().is_some(), "the text is read-only");
    assert_eq!(locked.label(), "");
    assert_eq!(drawn_marks(&locked), 1, "no title, locked: the mark stays");
}

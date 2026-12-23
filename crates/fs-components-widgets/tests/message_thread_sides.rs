//! `message-thread`: whose message it is (the VIEWER's, never a field of the message), the order, the day lines in the zone of the
//! reader, and the unread line.
//!
//! Mutants (each must turn a test red):
//! - the side is read from a field of the message (`own`, `mine`, `side`) instead of the viewer   -> `own_is_the_viewers_never_a_field_of_the_message`
//! - the side is `Own` when there is no viewer                                                    -> `without_a_viewer_nothing_is_own`
//! - the messages keep the order of the source (no sort by `sent`)                                -> `messages_are_in_time_order`
//! - the day is cut at UTC midnight, not at the midnight of the reader's zone                     -> `a_day_line_stands_at_the_midnight_of_the_viewers_zone`
//! - a day line is drawn for every message                                                        -> `a_day_line_stands_at_the_midnight_of_the_viewers_zone`
//! - the unread line is drawn before every message, or after the first unread one                 -> `the_unread_line_stands_before_the_first_unread_message`
//! - the day heading is formatted by the block (not by the date names of the context)             -> `the_day_heading_comes_from_the_date_names`

mod common;
mod thread_support;

use common::serial;
use fs_components_form::form_view::{DrawCtx, PlaceInfo};
use fs_components_form::form_write::NoWrite;
use fs_components_widgets::message_thread::{Item, Reading, Side};
use fs_kernel_words::{DateNames, Width};
use thread_support::{ANNA, ME, count, ctx, drawn, host, input, msg};

fn sides(data: &fs_components_form::form_read::FormInput, east: i16) -> Vec<(String, Side)> {
    let h = host(&[]);
    Reading::of(data, &ctx(&h, fs_kernel_words::Locale::english(), east))
        .items
        .into_iter()
        .filter_map(|i| match i {
            Item::Message(m) => Some((m.key, m.side)),
            _ => None,
        })
        .collect()
}

#[test]
fn own_is_the_viewers_never_a_field_of_the_message() {
    let _one = serial();
    // The decoy channels say the opposite of the truth: `anna` claims "mine", `me` claims "theirs".
    let data = input(vec![
        msg(
            "a",
            &[
                ("author", ANNA),
                ("sent", "2026-12-01T10:00:00Z"),
                ("own", "true"),
                ("mine", "true"),
                ("side", "own"),
            ],
        ),
        msg(
            "b",
            &[
                ("author", ME),
                ("sent", "2026-12-01T10:05:00Z"),
                ("own", "false"),
                ("side", "other"),
            ],
        ),
    ]);
    assert_eq!(
        sides(&data, 0),
        [("a".to_owned(), Side::Other), ("b".to_owned(), Side::Own)]
    );
    let tree = drawn(data, &host(&[]), 0);
    assert_eq!(count(&tree, "fs-mt-own"), 1);
    assert_eq!(count(&tree, "fs-mt-other"), 1);
    let own = tree
        .query_by_id(&thread_support::message_id("b"))
        .expect("message b");
    assert!(tree.element_registry().has_class(own, "fs-mt-own"));
}

#[test]
fn without_a_viewer_nothing_is_own() {
    let _one = serial();
    let bare = DrawCtx::new(
        PlaceInfo::default(),
        (
            fs_components_themes::style(fs_components_styles::StyleId::Admin),
            false,
        ),
        std::sync::Arc::new(str::to_owned),
        fs_kernel_words::Locale::english(),
        std::sync::Arc::new(NoWrite),
        std::sync::Arc::new(|| input(Vec::new())),
    );
    let data = input(vec![msg(
        "a",
        &[("author", ME), ("sent", "2026-12-01T10:00:00Z")],
    )]);
    let reading = Reading::of(&data, &bare);
    assert!(matches!(&reading.items[1], Item::Message(m) if m.side == Side::Other));
}

#[test]
fn messages_are_in_time_order() {
    let _one = serial();
    let data = input(vec![
        msg(
            "late",
            &[("author", ANNA), ("sent", "2026-12-01T12:00:00Z")],
        ),
        msg("none", &[("author", ANNA)]),
        msg("early", &[("author", ME), ("sent", "2026-12-01T08:00:00Z")]),
    ]);
    let order: Vec<String> = sides(&data, 0).into_iter().map(|(k, _)| k).collect();
    assert_eq!(order, ["early", "late", "none"]);
}

#[test]
fn a_day_line_stands_at_the_midnight_of_the_viewers_zone() {
    let _one = serial();
    let data = input(vec![
        msg("a", &[("author", ANNA), ("sent", "2026-12-01T21:30:00Z")]),
        msg("b", &[("author", ANNA), ("sent", "2026-12-01T23:30:00Z")]),
        msg("c", &[("author", ANNA), ("sent", "2026-12-02T00:10:00Z")]),
    ]);
    // In UTC: 1 Dec holds a and b, 2 Dec holds c -> two lines.
    let utc = drawn(data.clone(), &host(&[]), 0);
    assert_eq!(count(&utc, "fs-mt-day"), 2);
    // Two hours east: a is 23:30 on 1 Dec, b and c are on 2 Dec -> two lines, but a and b no longer share a day.
    let east = Reading::of(
        &data,
        &ctx(&host(&[]), fs_kernel_words::Locale::english(), 120),
    );
    let days: Vec<usize> = east
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| matches!(i, Item::Day(_)))
        .map(|(n, _)| n)
        .collect();
    assert_eq!(days, [0, 2], "a alone on one day, b and c on the next");
    // Three hours west: all three are on 1 Dec -> one line.
    let west = drawn(data, &host(&[]), -180);
    assert_eq!(count(&west, "fs-mt-day"), 1);
}

#[test]
fn the_day_heading_comes_from_the_date_names() {
    let _one = serial();
    let data = input(vec![msg(
        "a",
        &[("author", ANNA), ("sent", "2026-12-24T10:00:00Z")],
    )]);
    let tree = drawn(data, &host(&[]), 0);
    // The date names of the context (here the neutral ones); a host with a language package gives the words of its language.
    let expected = fs_kernel_mf2::NeutralDateNames.day_title(2026, 12, 24, Width::Long);
    assert_eq!(
        thread_support::texts_in(&tree, "message-thread-day"),
        [expected]
    );
}

#[test]
fn the_unread_line_stands_before_the_first_unread_message() {
    let _one = serial();
    let data = input(vec![
        msg("a", &[("author", ANNA), ("sent", "2026-12-01T08:00:00Z")]),
        msg(
            "b",
            &[
                ("author", ANNA),
                ("sent", "2026-12-01T09:00:00Z"),
                ("unread-from", "b"),
            ],
        ),
        msg("c", &[("author", ANNA), ("sent", "2026-12-01T10:00:00Z")]),
    ]);
    let reading = Reading::of(
        &data,
        &ctx(&host(&[]), fs_kernel_words::Locale::english(), 0),
    );
    let shape: Vec<&str> = reading
        .items
        .iter()
        .map(|i| match i {
            Item::Day(_) => "day",
            Item::Unread => "unread",
            Item::Message(m) => m.key.as_str(),
        })
        .collect();
    assert_eq!(shape, ["day", "a", "unread", "b", "c"]);
    let tree = drawn(data, &host(&[]), 0);
    assert_eq!(count(&tree, "fs-mt-unread"), 1);
}

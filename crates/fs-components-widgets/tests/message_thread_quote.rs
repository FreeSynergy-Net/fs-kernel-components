//! `message-thread`: a quote is drawn ONLY from the rows the viewer already got; a message that is not in the set is "missing" and
//! the block never asks for it (by id or any other way).
//!
//! Mutants (each must turn a test red):
//! - a quote of a message that is not in the set is left out (no word)                        -> `a_reply_to_an_unseen_message_says_missing`
//! - a quote of a message that is not in the set is drawn from somewhere else (`reread`)      -> `the_block_never_asks_for_a_quoted_message`
//! - the block asks the host's content port or the write port for the quoted id               -> `the_block_never_asks_for_a_quoted_message`
//! - a quote of a message in the set shows the word "missing", or another author's name       -> `a_quote_of_a_loaded_message_shows_its_author_and_start`
//! - the excerpt is not cut at its limit                                                      -> `a_long_quote_is_cut`
//! - the quote draws the whole body, also of a refused (html) message                         -> `a_quote_of_a_refused_body_draws_no_html`

mod common;
mod thread_support;

use std::sync::atomic::Ordering;

use common::serial;
use thread_support::{ANNA, ME, drawn, host, input, msg, texts_in};

const MISSING: &str = "The message this answers is not shown here.";

#[test]
fn a_quote_of_a_loaded_message_shows_its_author_and_start() {
    let _one = serial();
    let data = input(vec![
        msg(
            "q",
            &[
                ("author", ANNA),
                ("sent", "2026-12-01T09:00:00Z"),
                ("body", "Lunch at noon?\nBring the files."),
            ],
        ),
        msg(
            "r",
            &[
                ("author", ME),
                ("sent", "2026-12-01T09:05:00Z"),
                ("body", "Yes"),
                ("in-reply-to", "q"),
            ],
        ),
    ]);
    let tree = drawn(data, &host(&[]), 0);
    let quote = texts_in(&tree, "message-thread-quote");
    assert_eq!(quote, ["urn:x:anna: Lunch at noon?"]);
}

#[test]
fn a_reply_to_an_unseen_message_says_missing() {
    let _one = serial();
    let data = input(vec![msg(
        "r",
        &[
            ("author", ME),
            ("sent", "2026-12-01T09:05:00Z"),
            ("body", "Yes"),
            ("in-reply-to", "not-loaded"),
        ],
    )]);
    let tree = drawn(data, &host(&[]), 0);
    assert_eq!(texts_in(&tree, "message-thread-quote"), [MISSING]);
}

#[test]
fn the_block_never_asks_for_a_quoted_message() {
    let _one = serial();
    let h = host(&["reply", "react", "retry"]);
    let data = input(vec![
        msg("r1", &[("author", ME), ("in-reply-to", "hidden-from-me")]),
        msg("r2", &[("author", ME), ("in-reply-to", "urn:x:pic-1")]),
    ]);
    let tree = drawn(data, &h, 0);
    assert_eq!(thread_support::count(&tree, "fs-mt-quote"), 2);
    assert!(
        h.asked.lock().unwrap().is_empty(),
        "no content was asked for"
    );
    assert_eq!(
        h.rereads.load(Ordering::Relaxed),
        0,
        "the form was not read again"
    );
    assert!(h.fired.lock().unwrap().is_empty(), "no gesture was fired");
}

#[test]
fn a_long_quote_is_cut() {
    let _one = serial();
    let long = "x".repeat(400);
    let data = input(vec![
        msg(
            "q",
            &[
                ("author", ANNA),
                ("sent", "2026-12-01T09:00:00Z"),
                ("body", long.as_str()),
            ],
        ),
        msg(
            "r",
            &[
                ("author", ME),
                ("sent", "2026-12-01T09:05:00Z"),
                ("in-reply-to", "q"),
            ],
        ),
    ]);
    let quote = &texts_in(&drawn(data, &host(&[]), 0), "message-thread-quote")[0];
    let limit = fs_components_widgets::message_thread::ThreadLimits::standard().excerpt();
    assert!(quote.ends_with('\u{2026}'), "{quote}");
    assert_eq!(
        quote.trim_start_matches("urn:x:anna: ").chars().count(),
        limit + 1
    );
}

#[test]
fn a_quote_of_a_refused_body_draws_no_html() {
    let _one = serial();
    let data = input(vec![
        msg(
            "q",
            &[
                ("author", ANNA),
                ("sent", "2026-12-01T09:00:00Z"),
                ("body", "<script>x</script>"),
                ("body-media-type", "text/html"),
            ],
        ),
        msg(
            "r",
            &[
                ("author", ME),
                ("sent", "2026-12-01T09:05:00Z"),
                ("in-reply-to", "q"),
            ],
        ),
    ]);
    let quote = &texts_in(&drawn(data, &host(&[]), 0), "message-thread-quote")[0];
    assert!(!quote.contains("script"), "{quote}");
}

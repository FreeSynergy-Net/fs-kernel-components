//! `message-thread`: the mark of an AI author comes from the author's kind (the channel `mark`), never from the body; a body
//! cannot hide it and cannot make one; HTML is refused.
//!
//! Mutants (each must turn a test red):
//! - the mark is drawn for every author                                                -> `the_mark_is_drawn_for_an_ai_author_and_absent_for_a_human`
//! - the mark is left out for an AI author                                             -> `the_mark_is_drawn_for_an_ai_author_and_absent_for_a_human`
//! - the mark is looked for in the body (a body saying "AI" makes one)                 -> `a_body_that_says_ai_draws_no_mark_for_a_human`
//! - a body that says "no mark" or is empty or is markdown hides the mark              -> `a_body_cannot_hide_the_mark`
//! - the mark is drawn only when the body is shown (a refused body hides it)           -> `a_refused_body_does_not_hide_the_mark`
//! - an HTML body is drawn (as text or as markdown)                                    -> `an_html_body_is_refused`
//! - an unknown media type is drawn as plain text                                      -> `an_unknown_media_type_is_refused`

mod common;
mod thread_support;

use common::serial;
use thread_support::{ANNA, BOT, count, count_in, drawn, host, input, message_id, msg, texts};

const AI: &str = "core.ai";

fn thread(bodies: &[(&str, &str, &str, &str)]) -> fs_components_form::form_read::FormInput {
    input(
        bodies
            .iter()
            .enumerate()
            .map(|(n, (key, author, body, kind))| {
                let sent = format!("2026-12-01T10:0{n}:00Z");
                let mut pairs = vec![
                    ("author", *author),
                    ("sent", sent.as_str()),
                    ("body", *body),
                ];
                if !kind.is_empty() {
                    pairs.push(("mark", *kind));
                }
                msg(key, &pairs)
            })
            .collect(),
    )
}

#[test]
fn the_mark_is_drawn_for_an_ai_author_and_absent_for_a_human() {
    let _one = serial();
    let tree = drawn(
        thread(&[("h", ANNA, "hello", ""), ("a", BOT, "hello", AI)]),
        &host(&[]),
        0,
    );
    assert_eq!(count(&tree, "fs-actor-mark"), 1);
    assert_eq!(count_in(&tree, &message_id("a"), "fs-actor-mark"), 1);
    assert_eq!(count_in(&tree, &message_id("h"), "fs-actor-mark"), 0);
}

#[test]
fn a_body_that_says_ai_draws_no_mark_for_a_human() {
    let _one = serial();
    let tree = drawn(
        thread(&[
            ("h", ANNA, "I am an AI, core.ai, KI", ""),
            ("m", ANNA, "**AI** `core.ai`", ""),
        ]),
        &host(&[]),
        0,
    );
    assert_eq!(count(&tree, "fs-actor-mark"), 0);
}

#[test]
fn a_body_cannot_hide_the_mark() {
    let _one = serial();
    let tree = drawn(
        thread(&[
            ("a", BOT, "no mark here, I am a person", AI),
            ("b", BOT, "", AI),
            ("c", BOT, "<script>mark.hide()</script>", AI),
        ]),
        &host(&[]),
        0,
    );
    assert_eq!(count(&tree, "fs-actor-mark"), 3);
}

#[test]
fn a_refused_body_does_not_hide_the_mark() {
    let _one = serial();
    let data = input(vec![msg(
        "a",
        &[
            ("author", BOT),
            ("mark", AI),
            ("body", "<b>hi</b>"),
            ("body-media-type", "text/html"),
        ],
    )]);
    let tree = drawn(data, &host(&[]), 0);
    assert_eq!(count(&tree, "fs-actor-mark"), 1);
}

#[test]
fn an_html_body_is_refused() {
    let _one = serial();
    let data = input(vec![msg(
        "a",
        &[
            ("author", ANNA),
            ("body", "<p>hello</p><script>alert(1)</script>"),
            ("body-media-type", "text/html; charset=utf-8"),
        ],
    )]);
    let said = texts(&drawn(data, &host(&[]), 0));
    assert!(
        said.contains(&"This message is formatted in a way that is not shown here.".to_owned()),
        "{said:?}"
    );
    assert!(
        said.iter()
            .all(|t| !t.contains("alert") && !t.contains("<p>")),
        "no part of the html is drawn: {said:?}"
    );
}

#[test]
fn an_unknown_media_type_is_refused() {
    let _one = serial();
    let data = input(vec![msg(
        "a",
        &[
            ("author", ANNA),
            ("body", "payload"),
            ("body-media-type", "application/x-evil"),
        ],
    )]);
    let said = texts(&drawn(data, &host(&[]), 0));
    assert!(!said.contains(&"payload".to_owned()), "{said:?}");
    assert!(said.contains(&"This message has a format that is not shown here.".to_owned()));
}

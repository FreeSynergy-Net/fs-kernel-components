//! `message-thread`: reactions, delivery, gestures, states and words.
//!
//! Mutants (each must turn a test red):
//! - equal reactions are listed apart, or counted wrong                                       -> `reactions_are_grouped_with_counts`
//! - a delivery state shows another state's word, or none                                    -> `each_delivery_state_has_its_own_word_and_class`
//! - a word that is no delivery state draws a mark                                           -> `an_unknown_delivery_word_draws_nothing`
//! - a gesture the place does not bind is drawn as a control                                 -> `only_the_gestures_the_place_binds_are_drawn`
//! - `retry` is drawn on a message that did not fail                                         -> `only_the_gestures_the_place_binds_are_drawn`
//! - a press fires another gesture or another record                                         -> `a_press_fires_the_gesture_for_its_record`
//! - the thread sends something (the host's `send` panics)                                   -> `a_press_fires_the_gesture_for_its_record`
//! - empty, busy, failed and partial look like a thread of messages                          -> `each_state_says_its_word`
//! - a word is missing in German                                                             -> `the_words_come_in_both_languages`

mod common;
mod thread_support;

use common::{Input, layout, serial};
use fs_components_core::form_view::BlincFormView;
use fs_components_core::states::Load;
use fs_components_widgets::message_thread::form_view::View;
use fs_components_widgets::message_thread::{KEYS, TEXTS, pairs_missing};
use fs_components_words::Locale;
use thread_support::{ANNA, ME, count, ctx, drawn, host, input, mount, msg, texts, texts_in};

#[test]
fn reactions_are_grouped_with_counts() {
    let _one = serial();
    let row = fs_components_core::form_read::FormRow::of("a", &[("author", ANNA)]).with_values(
        "reactions",
        &[("r", "+1"), ("r", "ok"), ("r", "+1"), ("r", "+1")],
    );
    let tree = drawn(input(vec![row]), &host(&[]), 0);
    assert_eq!(count(&tree, "fs-mt-reaction"), 2);
    let said = texts(&tree);
    assert!(said.windows(2).any(|w| w == ["+1", "3"]), "{said:?}");
    assert!(said.windows(2).any(|w| w == ["ok", "1"]), "{said:?}");
}

#[test]
fn each_delivery_state_has_its_own_word_and_class() {
    let _one = serial();
    for (state, word, class) in [
        ("sent", "Sent", "fs-mt-delivery-sent"),
        ("delivered", "Delivered", "fs-mt-delivery-delivered"),
        ("failed", "Not delivered", "fs-mt-delivery-failed"),
    ] {
        let tree = drawn(
            input(vec![msg("a", &[("author", ME), ("delivery", state)])]),
            &host(&[]),
            0,
        );
        assert_eq!(texts_in(&tree, "message-thread-delivery"), [word]);
        assert_eq!(count(&tree, class), 1, "{state}");
    }
}

#[test]
fn an_unknown_delivery_word_draws_nothing() {
    let _one = serial();
    let tree = drawn(
        input(vec![msg(
            "a",
            &[("author", ME), ("delivery", "read-by-god")],
        )]),
        &host(&[]),
        0,
    );
    assert_eq!(count(&tree, "fs-mt-delivery"), 0);
}

#[test]
fn only_the_gestures_the_place_binds_are_drawn() {
    let _one = serial();
    let data = input(vec![
        msg("ok", &[("author", ME), ("delivery", "delivered")]),
        msg("bad", &[("author", ME), ("delivery", "failed")]),
    ]);
    let none = drawn(data.clone(), &host(&[]), 0);
    assert_eq!(count(&none, "fs-mt-action"), 0);
    let reply_only = drawn(data.clone(), &host(&["reply"]), 0);
    assert_eq!(count(&reply_only, "fs-mt-action"), 2);
    let all = drawn(data, &host(&["reply", "react", "retry"]), 0);
    // reply and react on both messages, retry on the failed one only
    assert_eq!(count(&all, "fs-mt-action"), 5);
    assert!(all.query_by_id("message-thread-retry-bad").is_some());
    assert!(all.query_by_id("message-thread-retry-ok").is_none());
}

#[test]
fn a_press_fires_the_gesture_for_its_record() {
    let _one = serial();
    let h = host(&["reply", "react", "retry"]);
    let data = input(vec![
        msg("one", &[("author", ANNA)]),
        msg("two", &[("author", ME), ("delivery", "failed")]),
    ]);
    let mut tree = layout(mount(data, &h, 0).build(600.0, 800.0), 600.0, 800.0);
    let mut pointer = Input::new();
    pointer.click(&mut tree, "message-thread-reply-one");
    pointer.click(&mut tree, "message-thread-retry-two");
    pointer.click(&mut tree, "message-thread-react-two");
    assert_eq!(
        *h.fired.lock().unwrap(),
        [
            ("reply".to_owned(), Some("one".to_owned())),
            ("retry".to_owned(), Some("two".to_owned())),
            ("react".to_owned(), Some("two".to_owned())),
        ]
    );
}

#[test]
fn each_state_says_its_word() {
    let _one = serial();
    let h = host(&[]);
    let say = |load: Load, rows: Vec<_>| {
        let mut data = input(rows);
        data.load = load;
        let tree = drawn(data, &h, 0);
        (texts(&tree), count(&tree, "fs-mt-message"))
    };
    assert_eq!(
        say(Load::Ready, vec![]),
        (vec!["No messages here yet.".to_owned()], 0)
    );
    assert_eq!(say(Load::Empty, vec![]).1, 0);
    assert_eq!(
        say(Load::Loading, vec![]),
        (vec!["Loading messages.".to_owned()], 0)
    );
    assert_eq!(
        say(Load::Failed(String::new()), vec![]),
        (vec!["The messages could not be loaded.".to_owned()], 0)
    );
    assert_eq!(
        say(Load::Failed("Offline".to_owned()), vec![]).0,
        ["Offline"]
    );
    let (said, n) = say(
        Load::Partial {
            missing: vec!["x".to_owned()],
            total: 2,
        },
        vec![msg("a", &[("author", ANNA), ("body", "hi")])],
    );
    assert_eq!(n, 1);
    assert!(
        said.contains(&"Some messages could not be loaded.".to_owned()),
        "{said:?}"
    );
    assert!(said.contains(&"hi".to_owned()));
}

#[test]
fn the_words_come_in_both_languages() {
    let _one = serial();
    assert!(pairs_missing().is_empty(), "{:?}", pairs_missing());
    assert_eq!(TEXTS.len(), 2);
    for key in KEYS {
        for source in TEXTS {
            assert!(
                source.text.contains(&format!("{key} =")),
                "{key} in {}",
                source.language
            );
        }
    }
    let h = host(&[]);
    let german = View.mount(input(vec![]), ctx(&h, Locale::parse("de").expect("de"), 0));
    let tree = layout(german.build(600.0, 800.0), 600.0, 800.0);
    assert!(texts(&tree).contains(&"Noch keine Nachrichten hier.".to_owned()));
}

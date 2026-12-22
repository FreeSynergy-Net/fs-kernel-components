//! One message as elements: the author with the mark, the quote, the body, the picture, the reactions, the gestures and the delivery.
//!
//! Pattern: Adapter (a [`Message`] in, Blinc layout out). The block fires the three gestures `reply`, `react` and `retry` through the
//! write port of the place and sends nothing itself: sending is a workflow behind the place (CLAUDE.md 7a.15). A gesture the place
//! does not bind (`may_fire` says no) draws no control.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_core::actor_mark::beside;
use fs_components_core::form_view::DrawCtx;
use fs_components_core::form_write::{Gesture, trigger};
use fs_components_core::row_commands::RowEvents;

use super::delivery::Delivery;
use super::draw_body;
use super::message::{Message, Side};
use super::state::Interaction;
use super::words::{REACT, REPLY, RETRY, SHOW_MORE, Words};

/// What drawing a message needs besides the message.
pub struct Cx<'a> {
    /// The words.
    pub words: Words<'a>,
    /// The context of the host.
    pub ctx: &'a DrawCtx,
    /// What the reader opened.
    pub act: Arc<Interaction>,
    /// The choice of the page.
    pub rows: Arc<dyn RowEvents>,
    /// The width the body may take.
    pub width: f32,
}

/// A pressable word: `id`, the sentence, what happens.
fn control(
    id: String,
    class: &'static str,
    sentence: String,
    press: impl Fn() + Send + Sync + 'static,
) -> Div {
    div()
        .id(id)
        .class(class)
        .attr("role", "button")
        .cursor_pointer()
        .child(text(sentence))
        .on_click(move |_| press())
}

/// The gesture `word` for `key`, as a control, when the place binds it.
fn gesture(cx: &Cx<'_>, key: &str, word: &'static str, sentence: &str) -> Option<Div> {
    cx.ctx.write.may_fire(Gesture::new(word), Some(key)).ok()?;
    let (write, said) = (Arc::clone(&cx.ctx.write), key.to_owned());
    Some(control(
        format!("message-thread-{word}-{key}"),
        "fs-mt-action",
        sentence.to_owned(),
        move || {
            // A refusal is the host's to say; the thread has nothing to add.
            let _ = write.fire(Gesture::new(word), Some(&said), &[]);
        },
    ))
}

/// The message as an element.
pub fn build(m: &Message, cx: &Cx<'_>) -> Div {
    let side = match m.side {
        Side::Own => "fs-mt-own",
        Side::Other => "fs-mt-other",
    };
    let key = m.key.clone();
    let chosen = Arc::clone(&cx.rows);
    let mut root = div()
        .id(format!("message-thread-message-{}", m.key))
        .class("fs-mt-message")
        .class(side)
        .on_click(move |_| chosen.choose(&key));
    if cx.rows.is_chosen(&m.key) {
        root = root.class("fs-mt-chosen");
    }
    root = root.child(author(m));
    if let Some(quote) = draw_body::quote(&m.quote, &cx.words) {
        root = root.child(quote);
    }
    root = root.child(draw_body::body(
        &m.body,
        &cx.words,
        cx.ctx.look.0,
        cx.width,
        || {
            let (act, key) = (Arc::clone(&cx.act), m.key.clone());
            control(
                format!("message-thread-more-{}", m.key),
                "fs-mt-more",
                cx.words.say(SHOW_MORE),
                move || act.expand(&key),
            )
        },
    ));
    if let Some(picture) = &m.picture {
        root = root.child(draw_body::picture(picture, &cx.words, || {
            let (act, key) = (Arc::clone(&cx.act), m.key.clone());
            control(
                format!("message-thread-picture-ask-{}", m.key),
                "fs-mt-more",
                cx.words.say(super::words::IMAGE),
                move || act.open_picture(&key),
            )
        }));
    }
    if !m.reactions.is_empty() {
        root = root.child(reactions(m));
    }
    root = root.child(actions(m, cx));
    match m.delivery {
        Some(state) => root.child(delivery(state, &cx.words)),
        None => root,
    }
}

/// The author, with the mark of their kind beside the name. The mark comes from the channel `mark` and from nothing else.
fn author(m: &Message) -> Div {
    match &m.mark {
        Some(mark) => beside(&m.author, "fs-mt-author", mark),
        None => div().child(text(m.author.clone()).class("fs-mt-author")),
    }
    .id("message-thread-author")
}

fn reactions(m: &Message) -> Div {
    m.reactions.iter().fold(
        div()
            .class("fs-mt-reactions")
            .id("message-thread-reactions"),
        |row, r| {
            row.child(
                div()
                    .class("fs-mt-reaction")
                    .child(text(r.sign.clone()))
                    .child(text(r.count.to_string())),
            )
        },
    )
}

fn actions(m: &Message, cx: &Cx<'_>) -> Div {
    let mut row = div().class("fs-mt-actions");
    let mut add = |word: &'static str, id: &str| {
        if let Some(c) = gesture(cx, &m.key, word, &cx.words.say(id)) {
            row = std::mem::replace(&mut row, div()).child(c);
        }
    };
    add(trigger::REPLY, REPLY);
    add(trigger::REACT, REACT);
    if m.delivery == Some(Delivery::Failed) {
        add(trigger::RETRY, RETRY);
    }
    row
}

fn delivery(state: Delivery, words: &Words<'_>) -> Div {
    div()
        .class("fs-mt-delivery")
        .class(state.class())
        .id("message-thread-delivery")
        .child(text(words.say(state.word())))
}

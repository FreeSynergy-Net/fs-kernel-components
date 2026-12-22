//! The block as elements.
//!
//! Pattern: Adapter — a [`Reading`] in, Blinc layout out. The lines come in the order the reading gave them: the day heading, the
//! unread line, the messages. With nothing to show the thread says so in words and draws no message.

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;

use super::draw_message::{Cx, build as message};
use super::reading::{Item, Reading, Shown};
use super::words::{BUSY, EMPTY, FAILED, PARTIAL, UNREAD};

/// The element of the block for `reading`.
pub fn build(reading: &Reading, cx: &Cx<'_>, width: f32, height: f32) -> Div {
    let mut root = div().id("message-thread").class("fs-mt").w(width);
    if height > 0.0 {
        root = root.h(height);
    }
    let note = |sentence: String| text(sentence).class("fs-mt-note").id("message-thread-note");
    match &reading.shown {
        Shown::Busy => return root.child(note(cx.words.say(BUSY))),
        Shown::Empty => {
            return root.child(
                div()
                    .class("fs-mt-empty")
                    .id("message-thread-empty")
                    .child(note(cx.words.say(EMPTY))),
            );
        }
        Shown::Failed(reason) => {
            let said = if reason.is_empty() {
                cx.words.say(FAILED)
            } else {
                reason.clone()
            };
            return root.child(note(said));
        }
        Shown::Messages => {}
    }
    if reading.partial {
        root = root.child(note(cx.words.say(PARTIAL)));
    }
    for item in &reading.items {
        root = root.child(match item {
            Item::Day(title) => div()
                .class("fs-mt-day")
                .id("message-thread-day")
                .child(text(title.clone())),
            Item::Unread => div()
                .class("fs-mt-unread")
                .id("message-thread-unread")
                .child(text(cx.words.say(UNREAD))),
            Item::Message(m) => message(m, cx),
        });
    }
    root
}

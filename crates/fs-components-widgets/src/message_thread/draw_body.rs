//! The body, the picture and the quote of a message as elements.
//!
//! Pattern: Adapter (a [`Body`] in, Blinc layout out). The body is only DRAWN here: a markdown body goes to the reading view of the
//! rich-text component (no caret, no handler, so nothing can be typed or focused), a plain body is text, and a link is plain text in
//! both (the block draws no clickable link: until `SchemePolicy::link` is released there is nothing to check a scheme with). A
//! picture is a box with a word until the reader asks; then the host's picture, drawn from what its content port gave.

use blinc_layout::div::{Div, div};
use blinc_layout::image::img;
use blinc_layout::prelude::text;
use fs_components_editor::Doc;
use fs_components_rich::still;
use fs_components_styles::StyleId;

use super::body::{Body, Rest};
use super::message::{Picture, Quote};
use super::words::{
    BODY_CUT, IMAGE_MISSING, IMAGE_REFUSED, IMAGE_TOO_LARGE, IMAGE_UNAVAILABLE, IMAGE_UNREADABLE,
    MISSING, Words,
};
use crate::picture_view::Shown;

/// The body of a message. `more` makes the control "show more" (its element is built by the caller, which owns the click).
pub fn body(
    body: &Body,
    words: &Words<'_>,
    style: StyleId,
    width: f32,
    more: impl FnOnce() -> Div,
) -> Div {
    let mut out = div().class("fs-mt-body").id("message-thread-body");
    let rest = match body {
        Body::Plain(plain, rest) => {
            out = out.child(text(plain.clone()));
            *rest
        }
        Body::Markdown(source, rest) => {
            out = out.child(still(&Doc::parse(source), style, width));
            *rest
        }
        Body::Refused(word) => {
            return out.child(text(words.say(word)).class("fs-mt-note"));
        }
    };
    match rest {
        Rest::Whole => out,
        Rest::Collapsed => out.child(more()),
        Rest::Cut => out.child(text(words.say(BODY_CUT)).class("fs-mt-note")),
    }
}

/// The quote line.
pub fn quote(quote: &Quote, words: &Words<'_>) -> Option<Div> {
    let line = match quote {
        Quote::None => return None,
        Quote::Of { author, excerpt } => format!("{author}: {excerpt}"),
        Quote::Missing => words.say(MISSING),
    };
    Some(
        div()
            .class("fs-mt-quote")
            .id("message-thread-quote")
            .child(text(line)),
    )
}

/// The picture of a message: `ask` is the box to press while the picture is closed.
pub fn picture(picture: &Picture, words: &Words<'_>, ask: impl FnOnce() -> Div) -> Div {
    let frame = div().class("fs-mt-picture").id("message-thread-picture");
    let note = |id: &str| frame_note(words.say(id));
    match picture {
        Picture::Closed => frame.child(ask()),
        Picture::Open(Shown::Picture(source)) => {
            frame.child(img(source.clone()).w(240.0).h(180.0).contain())
        }
        Picture::Open(Shown::Missing) => frame.child(note(IMAGE_MISSING)),
        Picture::Open(Shown::Refused) => frame.child(note(IMAGE_REFUSED)),
        Picture::Open(Shown::TooLarge) => frame.child(note(IMAGE_TOO_LARGE)),
        Picture::Open(Shown::Unreadable) => frame.child(note(IMAGE_UNREADABLE)),
        Picture::Open(_) => frame.child(note(IMAGE_UNAVAILABLE)),
    }
}

fn frame_note(sentence: String) -> Div {
    div().child(text(sentence).class("fs-mt-note"))
}

//! The block as elements.
//!
//! Pattern: Adapter — a [`Reading`] in, Blinc layout and Blinc's image out. The picture is fitted inside the stage (`contain`),
//! never cropped or stretched; with no picture the stage holds a sentence and nothing that looks like an image.

use blinc_layout::div::{Div, div};
use blinc_layout::image::img;
use blinc_layout::prelude::text;
use fs_components_core::actor_mark::beside;

use super::reading::{Reading, Shown};
use super::words::{EMPTY, LICENCE, MISSING, REFUSED, TOO_LARGE, UNAVAILABLE, UNREADABLE, Words};

/// The element of the block for `reading`.
pub fn build(reading: &Reading, words: &Words<'_>, width: f32, height: f32) -> Div {
    let mut root = div()
        .id("picture-view")
        .class("fs-pv")
        .w(width)
        .child(title(reading));
    if height > 0.0 {
        root = root.h(height);
    }
    root = root.child(stage(reading, words));
    if let Some(caption) = &reading.caption {
        root = root.child(
            text(caption.clone())
                .class("fs-pv-caption")
                .id("picture-view-caption"),
        );
    }
    if let Some(licence) = &reading.licence {
        root = root.child(
            div()
                .class("fs-pv-fact")
                .id("picture-view-licence")
                .child(text(words.say(LICENCE)).no_wrap())
                .child(text(licence.clone())),
        );
    }
    root
}

/// The title, with the mark of the actor beside it when the record has one.
fn title(reading: &Reading) -> Div {
    let line = match &reading.mark {
        Some(mark) => beside(&reading.title, "fs-pv-title", mark),
        None => div().child(text(reading.title.clone()).class("fs-pv-title")),
    };
    line.id("picture-view-title")
}

/// The stage: the picture, or the sentence that says why there is none.
fn stage(reading: &Reading, words: &Words<'_>) -> Div {
    let stage = div().class("fs-pv-stage").id("picture-view-stage");
    let note = |id: &str| {
        text(words.say(id))
            .class("fs-pv-note")
            .id("picture-view-note")
    };
    match &reading.shown {
        Shown::Picture(source) => stage.child(img(source.clone()).w_full().h_full().contain()),
        Shown::Nothing | Shown::Busy => stage.child(note(EMPTY)),
        Shown::Missing => stage.child(note(MISSING)),
        Shown::Refused => stage.child(note(REFUSED)),
        Shown::TooLarge => stage.child(note(TOO_LARGE)),
        Shown::Unavailable => stage.child(note(UNAVAILABLE)),
        Shown::Unreadable => stage.child(note(UNREADABLE)),
    }
}

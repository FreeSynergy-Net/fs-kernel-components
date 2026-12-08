//! The mark as an element: symbol and word, so it is told by more than a colour.
//!
//! Pattern: Adapter (a [`Mark`] in, a small box out), the one drawing for every list and page.

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;

use super::Mark;
use crate::icon::{Tone, icon_stroked};

/// The side of the symbol, in pixels.
const SYMBOL: f32 = 14.0;

/// CSS of the mark: only theme variables.
pub const STYLES: &str = r"
.fs-actor-mark { display: flex; flex-direction: row; align-items: center; flex-shrink: 0; gap: var(--space-1); padding: 0 var(--space-2); border-radius: var(--radius-default); background: var(--warning-bg); }
.fs-actor-mark-text { color: var(--text-primary); font-size: var(--text-sm); }
";

/// The name `words` with `mark` behind it, in one line.
#[must_use]
pub fn beside(words: &str, text_class: &str, mark: &Mark) -> Div {
    div()
        .flex_row()
        .items_center()
        .gap(1.0)
        .child(text(words.to_owned()).class(text_class))
        .child(element(mark))
}

/// The element of `mark`.
#[must_use]
pub fn element(mark: &Mark) -> Div {
    div()
        .class("fs-actor-mark")
        .child(icon_stroked(mark.glyph(), SYMBOL, Tone::Normal, Some(1.6)))
        .child(
            text(mark.word().to_owned())
                .class("fs-actor-mark-text")
                .no_wrap(),
        )
}

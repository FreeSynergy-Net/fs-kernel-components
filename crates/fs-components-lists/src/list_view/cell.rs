//! A text that does not fit its cell.
//!
//! Pattern: none — a pure function over the framework's text measurer — Blinc has no ellipsis of its own, so
//! a long text is cut with one here rather than at the cell's edge. Measured at the size the cells draw their text at: `--text-sm` of
//! the theme that is on (the style sheets say so), the default token when no theme is on; a theme with another size moves the cut with it.

use blinc_layout::text_measure::{TextLayoutOptions, measure_text_with_options};
use blinc_theme::{ThemeState, TypographyTokens};

/// Padding of a cell, generously.
const CELL_PADDING: f32 = 36.0;
/// The weight of a plain text.
const PLAIN: u16 = 400;
/// What a mark takes of the first cell, about.
pub(crate) const FIRST_CELL_MARK_ROOM: f32 = 80.0;
/// What closes a cut text.
const ELLIPSIS: char = '\u{2026}';

/// `text` as it fits a cell `width` pixels wide: as it is, or cut with an ellipsis.
pub fn fit_cell(text: &str, width: f32) -> String {
    fit_text(text, width - CELL_PADDING, text_size())
}

/// The size the text of a cell is drawn at: `--text-sm` of the theme that is on (the style sheets of the lists say so), the default token
/// when no theme is on. The style sheet draws the text of a list cell at the same token (`.fs-list-cell-text`), so measure and draw agree: a theme with another size moves the cut with the drawing.
pub(crate) fn text_size() -> f32 {
    ThemeState::try_get().map_or_else(
        || TypographyTokens::default().text_sm,
        |theme| theme.typography().text_sm,
    )
}

/// `text` as it fits `room` pixels when drawn at `size`: as it is, or cut with an ellipsis (never a cut letter).
#[must_use]
pub fn fit_text(text: &str, room: f32, size: f32) -> String {
    fit_weighted(text, room, size, PLAIN)
}

/// How wide `text` is when drawn at `size` in `weight`.
pub(crate) fn width_of(text: &str, size: f32, weight: u16) -> f32 {
    let mut options = TextLayoutOptions::new();
    options.font_weight = weight;
    measure_text_with_options(text, size, &options).width
}

/// [`fit_text`] for a text drawn in `weight`.
pub(crate) fn fit_weighted(text: &str, room: f32, size: f32, weight: u16) -> String {
    if text.is_empty() {
        return String::new();
    }
    if width_of(text, size, weight) <= room {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut fits, mut too_long) = (0, chars.len());
    while too_long - fits > 1 {
        let middle = usize::midpoint(fits, too_long);
        let mut candidate: String = chars[..middle].iter().collect();
        candidate.push(ELLIPSIS);
        if width_of(&candidate, size, weight) <= room {
            fits = middle;
        } else {
            too_long = middle;
        }
    }
    let mut cut: String = chars[..fits].iter().collect();
    cut.push(ELLIPSIS);
    cut
}

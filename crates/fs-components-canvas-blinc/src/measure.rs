//! Measuring text with Blinc.
//!
//! Pattern: Adapter (of the `Measure` port) – the model asks how much room a text takes; the answer is Blinc's own text
//! measurement at the sizes of the style, at zoom 1. Which lines a text breaks into (to draw it) is [`crate::layers`]'s.

use blinc_layout::text_measure::{TextLayoutOptions, measure_text_with_options};
use fs_components_canvas::{FitRules, Measure, TextRole, TextSize};
use fs_components_fields::Look;
use fs_components_form::view2d::{Coord, Span};

use crate::Face;

/// Pattern: Adapter – Blinc's text measurement for the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlincMeasure {
    title: f32,
    caption: f32,
    line: f32,
}

impl BlincMeasure {
    /// The measure for the text sizes of `look`.
    #[must_use]
    pub fn new(look: &Look) -> Self {
        let text = &look.style.text;
        Self {
            title: text.body,
            caption: text.caption,
            line: text.body_line / text.body,
        }
    }

    /// The pixel size of the font of `role`.
    pub(crate) fn size(&self, role: TextRole) -> f32 {
        match role {
            TextRole::Title => self.title,
            TextRole::Caption => self.caption,
        }
    }

    /// The line height share of a font size.
    pub(crate) fn line(&self) -> f32 {
        self.line
    }
}

impl Measure for BlincMeasure {
    fn measure(&self, words: &str, role: TextRole, wrap_at: Option<Span>) -> TextSize {
        let mut options = TextLayoutOptions::new().with_line_height(self.line);
        if let Some(width) = wrap_at {
            #[allow(clippy::cast_possible_truncation)]
            {
                options = options.with_max_width(width.get() as f32);
            }
        }
        let metrics = measure_text_with_options(words, self.size(role), &options);
        TextSize {
            width: Coord::saturating(f64::from(metrics.width.max(0.0))),
            height: Coord::saturating(f64::from(metrics.height.max(0.0))),
        }
    }
}

/// The size (across, down) an item with this face gets from its text under `rules`: for an owner that has no size of its own
/// for an item (a new note, a card made from words only).
#[must_use]
pub fn fitted_size(face: &Face, rules: &FitRules, measure: &dyn Measure) -> (Span, Span) {
    let mut lines = vec![(TextRole::Title, face.title())];
    if let Some(body) = face.body() {
        lines.push((TextRole::Caption, body));
    }
    rules.size_of(&lines, measure)
}

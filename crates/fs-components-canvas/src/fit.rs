//! How big an item is that has no size of its own.
//!
//! Pattern: Port (Measure) + Value Object – the toolkit measures text; the model asks through `Measure` and works out the size
//! from data (`data/node.toml`): the text, the padding, the least and the widest size. Tests use a fixed fake.

use fs_components_form::view2d::table::{bad, number, parse, span, word};
use fs_components_form::view2d::{Coord, Span, ViewProblem};

/// Pattern: Value Object – which line of an item a text is: the title or the line below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    /// The title (the text of a note).
    Title,
    /// The line below the title.
    Caption,
}

/// Pattern: Value Object – how much room a text takes (world units, not negative).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextSize {
    /// Across.
    pub width: Coord,
    /// Down, all lines.
    pub height: Coord,
}

/// Pattern: Port – the toolkit measures a text at zoom 1.
pub trait Measure: Send + Sync {
    /// The room `words` take in `role`; with `wrap_at` the lines break at that width and the height is that of all lines.
    fn measure(&self, words: &str, role: TextRole, wrap_at: Option<Span>) -> TextSize;
}

/// Pattern: Value Object – what happens to a text wider than the widest item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    /// It goes on a new line.
    Wrap,
    /// The item keeps growing.
    Grow,
}

/// Pattern: Value Object (from data) – the rules of the size of an item from its text.
#[derive(Clone, Debug, PartialEq)]
pub struct FitRules {
    min_width: Span,
    min_height: Span,
    padding: Span,
    gap: Span,
    max_width: Span,
    overflow: Overflow,
    min_font: Span,
    ellipsis: String,
}

impl FitRules {
    /// The default, from `data/node.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/node.toml")).expect("data/node.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong (`overflow` must be `wrap` or `grow`; the widest item must not be narrower
    /// than the least).
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let t = parse(text)?;
        let overflow = match word(&t, "node", "overflow")? {
            "wrap" => Overflow::Wrap,
            "grow" => Overflow::Grow,
            other => return Err(bad(&format!("node.overflow {other} is not wrap or grow"))),
        };
        let rules = Self {
            min_width: span(&t, "node", "min_width")?,
            min_height: span(&t, "node", "min_height")?,
            padding: Span::new(number(&t, "node", "padding")?)?,
            gap: Span::new(number(&t, "node", "gap")?)?,
            max_width: span(&t, "node", "max_width")?,
            overflow,
            min_font: span(&t, "text", "min_font_pixels")?,
            ellipsis: word(&t, "text", "ellipsis")?.to_owned(),
        };
        if rules.max_width.get() <= 2.0 * rules.padding.get() {
            return Err(bad("node.max_width must be above twice node.padding"));
        }
        if rules.max_width < rules.min_width {
            return Err(bad("node.max_width is below node.min_width"));
        }
        Ok(rules)
    }

    /// The space between the border and the text, and between two lines.
    #[must_use]
    pub fn spacing(&self) -> (Span, Span) {
        (self.padding, self.gap)
    }

    /// The text smaller than this on the screen (pixels) is not drawn.
    #[must_use]
    pub fn min_font(&self) -> Span {
        self.min_font
    }

    /// What replaces the end of a text that does not fit.
    #[must_use]
    pub fn ellipsis(&self) -> &str {
        &self.ellipsis
    }

    /// The size (across, down) of an item with these lines of text: as wide as the widest line and as high as all lines,
    /// with the padding, not below the least and (when wrapping) not wider than the widest.
    #[must_use]
    pub fn size_of(&self, lines: &[(TextRole, &str)], measure: &dyn Measure) -> (Span, Span) {
        let pad = self.padding.get();
        let wrap_at = match self.overflow {
            Overflow::Wrap => Span::new(self.max_width.get() - 2.0 * pad).ok(),
            Overflow::Grow => None,
        };
        let sizes: Vec<TextSize> = lines
            .iter()
            .filter(|(_, words)| !words.is_empty())
            .map(|(role, words)| measure.measure(words, *role, wrap_at))
            .collect();
        let widest = sizes.iter().map(|s| s.width.get()).fold(0.0, f64::max);
        let gaps =
            self.gap.get() * f64::from(u32::try_from(sizes.len().saturating_sub(1)).unwrap_or(0));
        let height = sizes.iter().map(|s| s.height.get()).sum::<f64>() + gaps;
        let mut width = (widest + 2.0 * pad).max(self.min_width.get());
        if self.overflow == Overflow::Wrap {
            width = width.min(self.max_width.get());
        }
        let size = |value: f64, least: Span| Span::new(value.max(least.get())).unwrap_or(least);
        (
            size(width, self.min_width),
            size(height + 2.0 * pad, self.min_height),
        )
    }
}

#[cfg(test)]
mod tests {
    use fs_components_form::view2d::{Coord, Span};

    use super::{FitRules, Measure, TextRole, TextSize};

    /// A fixed fake: every character is 8 wide, a line is 16 high.
    struct Fixed;

    impl Measure for Fixed {
        fn measure(&self, words: &str, _role: TextRole, wrap_at: Option<Span>) -> TextSize {
            let full = f64::from(u32::try_from(words.chars().count()).unwrap()) * 8.0;
            let (width, lines) = match wrap_at {
                Some(limit) if full > limit.get() => (limit.get(), (full / limit.get()).ceil()),
                _ => (full, 1.0),
            };
            TextSize {
                width: Coord::new(width).unwrap(),
                height: Coord::new(lines * 16.0).unwrap(),
            }
        }
    }

    fn size(lines: &[(TextRole, &str)]) -> (f64, f64) {
        let (w, h) = FitRules::standard().size_of(lines, &Fixed);
        (w.get(), h.get())
    }

    #[test]
    fn a_short_text_gets_the_least_size() {
        assert_eq!(size(&[(TextRole::Title, "Ok")]), (80.0, 40.0));
    }

    #[test]
    fn a_text_grows_the_item_with_the_padding() {
        // 12 characters = 96 wide + 2 * 10 padding; one line 16 + 2 * 10.
        assert_eq!(size(&[(TextRole::Title, "Windows is a")]), (116.0, 40.0));
    }

    #[test]
    fn a_long_text_stops_at_the_widest_and_wraps_to_more_lines() {
        let (w, h) = size(&[(TextRole::Title, &"x".repeat(100))]);
        assert_eq!(w, 260.0);
        // 800 / 240 = 4 lines of 16, plus the padding.
        assert_eq!(h, 4.0 * 16.0 + 20.0);
    }

    #[test]
    fn title_and_caption_add_up_with_the_gap() {
        let (_, h) = size(&[(TextRole::Title, "A"), (TextRole::Caption, "B")]);
        assert_eq!(h, 16.0 + 4.0 + 16.0 + 20.0);
    }

    #[test]
    fn the_rules_are_checked() {
        let text = include_str!("../data/node.toml");
        assert!(FitRules::parse(&text.replace("\"wrap\"", "\"spill\"")).is_err());
        assert!(FitRules::parse(&text.replace("max_width = 260.0", "max_width = 20.0")).is_err());
        // no room left for text: the widest is not above twice the padding
        let tight = text
            .replace("max_width = 260.0", "max_width = 20.0")
            .replace("min_width = 80.0", "min_width = 10.0");
        assert!(FitRules::parse(&tight).is_err());
    }
}

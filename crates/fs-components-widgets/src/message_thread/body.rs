//! What a message body is, by its media type, and how much of it is drawn.
//!
//! Pattern: Strategy by media type in ONE place ([`Body::of`] is the only `match` over the media types the block knows: plain,
//! markdown, and the two it refuses). A body NEVER decides anything beside itself: not the side, not the mark, not a link.
//! HTML is refused (the rich-text component has no sanitiser object yet; card in `CHECKLIST.md`), an unknown type is refused too.

use super::limits::{ThreadLimits, cut};
use super::words::{HTML_REFUSED, UNSUPPORTED};

/// What of a body is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// The whole body.
    Whole,
    /// The first part; the reader may ask for more ("show more").
    Collapsed,
    /// The first part of a body longer than the block draws at all (the rest is said to be cut).
    Cut,
}

/// A body ready to be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// Plain text (`text/plain`, or no media type).
    Plain(String, Rest),
    /// Markdown (`text/markdown`), drawn by the reading view of the rich-text component.
    Markdown(String, Rest),
    /// A body the block does not draw: the id of the sentence that says so.
    Refused(&'static str),
}

impl Body {
    /// The body `text` of the media type `media_type` (empty = plain), cut by `limits`; `expanded` = the reader asked for more.
    #[must_use]
    pub fn of(text: &str, media_type: &str, limits: &ThreadLimits, expanded: bool) -> Self {
        let main = media_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let (shown, rest) = Self::part(text, limits, expanded);
        match main.as_str() {
            "" | "text/plain" => Self::Plain(shown.to_owned(), rest),
            "text/markdown" => Self::Markdown(shown.to_owned(), rest),
            "text/html" | "application/xhtml+xml" => Self::Refused(HTML_REFUSED),
            _ => Self::Refused(UNSUPPORTED),
        }
    }

    fn part<'t>(text: &'t str, limits: &ThreadLimits, expanded: bool) -> (&'t str, Rest) {
        let (all, cut_off) = cut(text, limits.shown());
        if cut_off {
            return (all, Rest::Cut);
        }
        let (first, more) = cut(text, limits.collapsed());
        if more && !expanded {
            (first, Rest::Collapsed)
        } else {
            (all, Rest::Whole)
        }
    }

    /// The words of the body as plain text (for an excerpt); a refused body has none.
    #[must_use]
    pub fn plain(&self) -> &str {
        match self {
            Self::Plain(text, _) | Self::Markdown(text, _) => text,
            Self::Refused(_) => "",
        }
    }
}

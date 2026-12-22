//! How much of a message the block draws, read from data.
//!
//! Pattern: Value Object with a security floor – the three numbers the block obeys ship as data (`data/message-thread-limits.toml`);
//! the code holds a CEILING for each that no data may raise (stricter yes, weaker never).

use std::sync::OnceLock;

/// The most characters a body may be drawn collapsed, whatever the data says.
pub const CEILING_COLLAPSED: usize = 5_000;
/// The most characters a body may be drawn at all, whatever the data says.
pub const CEILING_SHOWN: usize = 100_000;
/// The most characters of a quoted excerpt, whatever the data says.
pub const CEILING_EXCERPT: usize = 500;

/// The shipped default.
const SHIPPED: &str = include_str!("../../data/message-thread-limits.toml");

/// What one message may be drawn at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThreadLimits {
    collapsed: usize,
    shown: usize,
    excerpt: usize,
}

impl ThreadLimits {
    /// The default, from `data/message-thread-limits.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        static STANDARD: OnceLock<ThreadLimits> = OnceLock::new();
        *STANDARD
            .get_or_init(|| Self::parse(SHIPPED).expect("data/message-thread-limits.toml is valid"))
    }

    /// Limits from the text of a data file; a value above its ceiling is cut down to it, and the collapsed length never passes the
    /// shown length.
    ///
    /// # Errors
    /// The name of the key that is missing, is no whole number, or is 0.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|e| format!("not TOML: {e}"))?;
        let number = |key: &str, ceiling: usize| {
            table
                .get("message")
                .and_then(|p| p.get(key))
                .and_then(toml::Value::as_integer)
                .and_then(|n| usize::try_from(n).ok())
                .filter(|n| *n > 0)
                .map(|n| n.min(ceiling))
                .ok_or_else(|| format!("message.{key} must be a whole number above 0"))
        };
        let shown = number("shown_chars", CEILING_SHOWN)?;
        Ok(Self {
            collapsed: number("collapsed_chars", CEILING_COLLAPSED)?.min(shown),
            shown,
            excerpt: number("excerpt_chars", CEILING_EXCERPT)?,
        })
    }

    /// The most characters drawn before "show more".
    #[must_use]
    pub const fn collapsed(&self) -> usize {
        self.collapsed
    }

    /// The most characters drawn at all.
    #[must_use]
    pub const fn shown(&self) -> usize {
        self.shown
    }

    /// The most characters of a quoted excerpt.
    #[must_use]
    pub const fn excerpt(&self) -> usize {
        self.excerpt
    }
}

/// The first `limit` characters of `text` and whether something was cut (never inside a character).
#[must_use]
pub fn cut(text: &str, limit: usize) -> (&str, bool) {
    match text.char_indices().nth(limit) {
        Some((end, _)) => (&text[..end], true),
        None => (text, false),
    }
}

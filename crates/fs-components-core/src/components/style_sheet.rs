//! The style data a component package ships.
//!
//! Pattern: Value Object – the CSS text of one package under a name of its own, so a signature never hands out a bare string.

/// The style sheet (CSS text) a component package brings with it; the host adds it to the theme of the window once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleSheet(String);

impl StyleSheet {
    /// A sheet from its CSS text.
    #[must_use]
    pub fn new(css: impl Into<String>) -> Self {
        Self(css.into())
    }

    /// The CSS text, for the outer edge (the theme).
    #[must_use]
    pub fn css(&self) -> &str {
        &self.0
    }
}

//! A layout as the text a store keeps.
//!
//! Pattern: Memento – the opaque form of a [`ColumnLayout`](super::ColumnLayout) for a store; only the layout reads and writes it.
//! The words are those of the old `list_view` (`order=a,b;hidden=c;width.a=120`), so a layout it kept still reads.

/// Pattern: Memento – the kept state of a layout. An edge value: the store sees text, never the layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredLayout(String);

impl StoredLayout {
    /// What a store gives back.
    #[must_use]
    pub fn from_text(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text for a store.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

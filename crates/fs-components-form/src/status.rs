//! What the status line of a hosted root says.
//!
//! Pattern: Value Object – the words and their kind are plain data; the toolkit draws them (a problem stands out).

/// What the status line says.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Something a person may want to know.
    Info(String),
    /// Something failed; drawn so that it stands out, and it stays until replaced or cleared.
    Problem(String),
}

impl Status {
    /// The words, whatever the kind.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Info(message) | Self::Problem(message) => message,
        }
    }

    /// Whether there are any words at all.
    #[must_use]
    pub fn has_words(&self) -> bool {
        !self.text().is_empty()
    }
}

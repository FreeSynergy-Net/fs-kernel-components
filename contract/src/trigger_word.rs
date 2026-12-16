//! One trigger word, checked once.
//!
//! Pattern: Value Object (parse, don't validate) - a trigger word is kebab case (a-z and `-`, not empty, no `-` at either end); the
//! check is made once, when the text becomes a [`TriggerWord`], and nobody downstream asks again.

use std::fmt;
use std::str::FromStr;

/// Why a text is no trigger word.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TriggerWordError {
    /// The text is empty.
    Empty,
    /// The text has a character other than a-z and `-`, or starts or ends with `-`; the text.
    NotKebab(String),
}

impl fmt::Display for TriggerWordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "a trigger word is not empty"),
            Self::NotKebab(w) => write!(f, "`{w}` is no kebab-case trigger word"),
        }
    }
}

impl std::error::Error for TriggerWordError {}

/// A trigger word (the name of a gesture slot): kebab case, checked when it is made.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriggerWord(String);

impl TriggerWord {
    /// The word `text`.
    ///
    /// # Errors
    /// [`TriggerWordError`] when it is empty or not kebab case.
    pub fn parse(text: &str) -> Result<Self, TriggerWordError> {
        if text.is_empty() {
            return Err(TriggerWordError::Empty);
        }
        let kebab = !text.starts_with('-')
            && !text.ends_with('-')
            && text.chars().all(|c| c.is_ascii_lowercase() || c == '-');
        if kebab {
            Ok(Self(text.to_owned()))
        } else {
            Err(TriggerWordError::NotKebab(text.to_owned()))
        }
    }

    /// The word as text: for the outer edge only (the wire, a slot name, a constant of the host).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TriggerWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for TriggerWord {
    type Err = TriggerWordError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

//! The name of a look: a complete word, lower case, as a settings value names it.
//!
//! Pattern: Newtype (parse, don't validate): a name is checked once at the edge; names are case-insensitive, so it is lower-cased here.

use std::fmt;

/// Why a word is no look name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookNameError {
    /// Blank.
    Empty,
    /// A comma, blank, slash or backslash inside: a name is one word, not a list or a path.
    NotOneWord,
}

/// The name of a look (`digits`, `analog`, `colour-icons`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookName(String);

impl LookName {
    /// A name from a settings word.
    ///
    /// # Errors
    /// [`LookNameError::Empty`] for a blank word, [`LookNameError::NotOneWord`] for a word with a comma, blank or path separator.
    pub fn parse(word: &str) -> Result<Self, LookNameError> {
        let word = word.trim();
        if word.is_empty() {
            return Err(LookNameError::Empty);
        }
        if word.contains(|c: char| c == ',' || c == '/' || c == '\\' || c.is_whitespace()) {
            return Err(LookNameError::NotOneWord);
        }
        Ok(Self(word.to_lowercase()))
    }

    /// The word.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LookName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

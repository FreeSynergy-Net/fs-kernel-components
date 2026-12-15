//! The trigger words (the gesture slot words) of the contract, read once from `triggers.toml`.
//!
//! Pattern: Registry (data-backed) - the list of the words is the file; this reader only checks the shape (each word once, kebab
//! case) and refuses a malformed file with a typed error.

use std::fmt;
use std::sync::OnceLock;

/// The text of `contract/triggers.toml`.
pub const TRIGGERS_FILE: &str = include_str!("../triggers.toml");

/// Why a trigger file is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TriggerFileError {
    /// The text is no TOML; the parser's message.
    NotToml(String),
    /// `triggers.words` is missing or no list of text.
    NoWords,
    /// A word is empty, has a character other than a-z and `-`, or starts or ends with `-`.
    BadWord(String),
    /// A word stands twice.
    Twice(String),
}

impl fmt::Display for TriggerFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotToml(why) => write!(f, "triggers file is no TOML: {why}"),
            Self::NoWords => write!(f, "triggers file has no list `triggers.words`"),
            Self::BadWord(w) => write!(f, "triggers file: `{w}` is no kebab-case word"),
            Self::Twice(w) => write!(f, "triggers file: `{w}` stands twice"),
        }
    }
}

impl std::error::Error for TriggerFileError {}

/// The trigger words, each once, in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerWords(Vec<String>);

impl TriggerWords {
    /// Read the words from the text of a trigger file.
    ///
    /// # Errors
    /// [`TriggerFileError`] when the text is no TOML, has no `triggers.words` list, or a word is malformed or twice.
    pub fn parse(text: &str) -> Result<Self, TriggerFileError> {
        let doc: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| TriggerFileError::NotToml(e.message().to_owned()))?;
        let list = doc
            .get("triggers")
            .and_then(|t| t.get("words"))
            .and_then(toml::Value::as_array)
            .ok_or(TriggerFileError::NoWords)?;
        let mut words: Vec<String> = Vec::with_capacity(list.len());
        for item in list {
            let word = item.as_str().ok_or(TriggerFileError::NoWords)?;
            let kebab = !word.is_empty()
                && !word.starts_with('-')
                && !word.ends_with('-')
                && word.chars().all(|c| c.is_ascii_lowercase() || c == '-');
            if !kebab {
                return Err(TriggerFileError::BadWord(word.to_owned()));
            }
            if words.iter().any(|w| w == word) {
                return Err(TriggerFileError::Twice(word.to_owned()));
            }
            words.push(word.to_owned());
        }
        Ok(Self(words))
    }

    /// The words in file order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }

    /// Whether `word` is a trigger word.
    #[must_use]
    pub fn contains(&self, word: &str) -> bool {
        self.0.iter().any(|w| w == word)
    }

    /// How many words there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there is no word (never so for the embedded file).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The trigger words of the embedded `triggers.toml`, parsed once.
///
/// # Panics
/// Only when the embedded file is malformed; the test `embedded_triggers_parse` of this crate fails first, so a tag never holds it.
#[must_use]
pub fn trigger_words() -> &'static TriggerWords {
    static WORDS: OnceLock<TriggerWords> = OnceLock::new();
    WORDS.get_or_init(|| {
        TriggerWords::parse(TRIGGERS_FILE).expect("contract/triggers.toml is valid (tested)")
    })
}

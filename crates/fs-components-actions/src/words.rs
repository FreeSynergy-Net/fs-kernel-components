//! The words a button row knows, as data.
//!
//! Pattern: Registry over data - `data/action-words.toml` lists the function words in the order the buttons stand, each with the
//! shared text that labels it and the icon name. A new word is a row in the file, never code.

use fs_components_words::Common;
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::{CheckedName, CommandWord};
use serde::Deserialize;
use std::fmt;

use fs_kernel_types::IconName;

/// The shipped words.
const SHIPPED: &str = include_str!("../data/action-words.toml");

/// Pattern: Value Object - what is known of one word: its label (a shared text object) and its icon.
#[derive(Clone, Debug)]
pub struct ActionWord {
    word: CommandWord,
    label: ObjectName,
    icon: IconName,
}

impl ActionWord {
    /// The word.
    #[must_use]
    pub fn word(&self) -> &CommandWord {
        &self.word
    }

    /// The label as a reference to the shared text, in the language of the reader.
    #[must_use]
    pub fn label(&self) -> Common {
        Common::new(self.label.clone())
    }

    /// The name of the label's text object.
    #[must_use]
    pub fn label_name(&self) -> &ObjectName {
        &self.label
    }

    /// The icon.
    #[must_use]
    pub fn icon(&self) -> &IconName {
        &self.icon
    }
}

/// Pattern: Value Object - a words file refused, and which row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordsError(String);

impl fmt::Display for WordsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WordsError {}

#[derive(Deserialize)]
struct File {
    word: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    word: String,
    label: String,
    icon: String,
}

/// Pattern: Registry - the words in the order of their buttons.
#[derive(Clone, Debug)]
pub struct ActionWords {
    words: Vec<ActionWord>,
}

impl ActionWords {
    /// The words as they are shipped.
    ///
    /// # Errors
    /// [`WordsError`] when the shipped file is broken (the tests read it).
    pub fn shipped() -> Result<Self, WordsError> {
        Self::read(SHIPPED)
    }

    /// The words of a file in the shape of `data/action-words.toml`.
    ///
    /// # Errors
    /// [`WordsError`]: not such a file, a name or an icon that breaks its rule, or a word given twice.
    pub fn read(file: &str) -> Result<Self, WordsError> {
        let parsed: File = toml::from_str(file).map_err(|e| WordsError(e.to_string()))?;
        let mut words: Vec<ActionWord> = Vec::new();
        for row in parsed.word {
            let refused =
                |problem: &dyn fmt::Display| WordsError(format!("{}: {problem}", row.word));
            let word = CommandWord::parse(&row.word).map_err(|e| refused(&e))?;
            if words.iter().any(|known| known.word == word) {
                return Err(refused(&"given twice"));
            }
            words.push(ActionWord {
                label: ObjectName::parse(&row.label).map_err(|e| refused(&e))?,
                icon: IconName::parse(&row.icon).map_err(|e| refused(&e))?,
                word,
            });
        }
        Ok(Self { words })
    }

    /// What is known of `word`; `None` for a word that has no button.
    #[must_use]
    pub fn find(&self, word: &CommandWord) -> Option<&ActionWord> {
        self.words.iter().find(|known| known.word == *word)
    }

    /// The words in the order of their buttons.
    pub fn all(&self) -> impl Iterator<Item = &ActionWord> {
        self.words.iter()
    }
}

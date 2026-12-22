//! What the stack reader tells and how a person reads it: a key and values, never a fixed sentence.
//!
//! Pattern: Value Object (message key + parameters). The words go through the caller's `Words` (Strategy, ADR 0057): the host
//! translates; `TEXTS` are the language files (data) a host reads with `Mf2Texts`.
//! Deviation: none; the notes are plain data, `say` only hands them to `Words`.

use std::fmt;

use fs_components_mf2::{Source, language_files};
use fs_components_words::{Args, Said, TextId, Words};

use crate::theme_css::CssThemeError;

/// Why the default theme was put below the stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Below {
    /// The stack had no usable theme.
    Empty,
    /// The stack together did not set every token.
    Incomplete {
        /// The lowest theme that was used.
        theme: String,
        /// The tokens nothing in the stack set, sorted.
        missing: Vec<String>,
    },
}

/// One thing the reader did not take as asked. Never silent: the host shows it (status line, log).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackNote {
    /// The default theme lies below the stack.
    DefaultBelow {
        /// Its name.
        default: &'static str,
        /// Why it was needed.
        why: Below,
    },
    /// No source has a theme of this name; it is skipped.
    NotFound {
        /// The name.
        name: String,
    },
    /// The name has a comma, a blank, a path or starts with a dot; it is skipped.
    BadName {
        /// The name.
        name: String,
    },
    /// A theme could not be read (not CSS, a value of the wrong kind, a part unreadable); it is skipped.
    Refused {
        /// The name.
        theme: String,
        /// The cause.
        error: CssThemeError,
    },
    /// A `.light` or `.dark` part lies in another folder than the common part of its theme (for example only `soft.light.css` in the user folder); it is not used.
    PartElsewhere {
        /// The theme.
        theme: String,
        /// `light` or `dark`.
        part: String,
    },
    /// A theme sets names no table knows; all names of the theme in one note.
    UnknownTokens {
        /// The name.
        theme: String,
        /// The variables, sorted.
        tokens: Vec<String>,
    },
}

impl StackNote {
    /// The text identifier of this note.
    pub fn id(&self) -> &'static str {
        match self {
            Self::DefaultBelow {
                why: Below::Empty, ..
            } => "theme.stack.default-empty",
            Self::DefaultBelow { .. } => "theme.stack.default-incomplete",
            Self::NotFound { .. } => "theme.stack.not-found",
            Self::BadName { .. } => "theme.stack.bad-name",
            Self::PartElsewhere { .. } => "theme.stack.part-elsewhere",
            Self::Refused { .. } => "theme.stack.refused",
            Self::UnknownTokens { .. } => "theme.stack.unknown-tokens",
        }
    }

    /// The values of the sentence, as text (lists joined by `, `).
    pub fn args(&self) -> Args {
        match self {
            Self::DefaultBelow { default, why } => {
                let a = Args::new().text("default", *default);
                match why {
                    Below::Empty => a,
                    Below::Incomplete { theme, missing } => {
                        a.text("theme", theme).text("missing", missing.join(", "))
                    }
                }
            }
            Self::NotFound { name } | Self::BadName { name } => Args::new().text("name", name),
            Self::PartElsewhere { theme, part } => {
                Args::new().text("theme", theme).text("part", part)
            }
            Self::Refused { theme, error } => {
                let (cause, detail) = match error {
                    CssThemeError::Parse(d) => ("parse", d.clone()),
                    CssThemeError::Missing(t) => ("missing", t.clone()),
                    CssThemeError::Invalid { token, value } => {
                        ("invalid", format!("{token}: {value}"))
                    }
                    CssThemeError::Registry(e) => ("registry", format!("{e:?}")),
                };
                Args::new()
                    .text("theme", theme)
                    .text("cause", cause)
                    .text("detail", detail)
            }
            Self::UnknownTokens { theme, tokens } => Args::new()
                .text("theme", theme)
                .count("count", tokens.len() as u64)
                .text("tokens", tokens.join(", ")),
        }
    }

    /// The sentence in the language of `words`.
    pub fn say(&self, words: &dyn Words) -> Said {
        words.say(&TextId::new(self.id()), &self.args())
    }
}

/// One line for logs without `Words`: the identifier and the values.
impl fmt::Display for StackNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id())?;
        for (name, value) in self.args().iter() {
            write!(f, " {name}={value:?}")?;
        }
        Ok(())
    }
}

/// The two language files of the notes, English first (`MessageFormat 2`); every note id is in both (`tests/theme_stack_notes.rs`).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

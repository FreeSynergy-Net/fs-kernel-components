//! Why a key map (or a layer of it) is refused, each with a stable code.
//!
//! Pattern: Result Object – a refusal names its code (a kebab word a text object can be keyed by) and the thing it is about.

use std::fmt;

/// Why a key map or a layer is refused.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyMapError {
    /// Not TOML, or not the shape of the file.
    Shape(String),
    /// A word that is not kebab-case.
    BadWord(String),
    /// A widget kind that is not kebab-case.
    BadKind(String),
    /// A chord that is no shortcut or names no key.
    BadChord(String),
    /// A word the vocabulary (`[words]`) does not list.
    UnknownWord(String),
    /// A word listed in both families.
    TwoFamilies(String),
    /// Two spellings of one chord in one kind (or in the default map).
    DuplicateChord(String),
    /// A binding on a chord of the reserved floor (Tab, Shift+Tab, F1, F6, F10, Escape ...): never rebindable.
    Reserved(String),
    /// A word a kind handles has no chord (neither the default map nor the kind gives one).
    NoChord(String),
    /// A chord of a kind (or of a person) names a word the kind does not handle.
    NotHandled(String),
}

impl KeyMapError {
    /// The stable code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Shape(_) => "keymap-shape",
            Self::BadWord(_) => "keymap-bad-word",
            Self::BadKind(_) => "keymap-bad-kind",
            Self::BadChord(_) => "keymap-bad-chord",
            Self::UnknownWord(_) => "keymap-unknown-word",
            Self::TwoFamilies(_) => "keymap-two-families",
            Self::DuplicateChord(_) => "keymap-duplicate-chord",
            Self::Reserved(_) => "keymap-reserved-chord",
            Self::NoChord(_) => "keymap-no-chord",
            Self::NotHandled(_) => "keymap-not-handled",
        }
    }
}

impl fmt::Display for KeyMapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Shape(what)
        | Self::BadWord(what)
        | Self::BadKind(what)
        | Self::BadChord(what)
        | Self::UnknownWord(what)
        | Self::TwoFamilies(what)
        | Self::DuplicateChord(what)
        | Self::Reserved(what)
        | Self::NoChord(what)
        | Self::NotHandled(what)) = self;
        write!(f, "{}: {what}", self.code())
    }
}

impl std::error::Error for KeyMapError {}

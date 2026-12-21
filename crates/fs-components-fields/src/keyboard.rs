//! The keyboard a one-line entry asks the system for.
//!
//! Pattern: Value Object (a small closed set, read in ONE place: the adapter `view/keyboard.rs`
//! that turns it into the input type of the toolkit). The words are the ones of the HTML standard
//! (`inputmode` / `autocomplete`), so nothing of the toolkit appears in the trait [`crate::BasicField`].

/// What kind of keys the system keyboard shows while the person types into the entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardKind {
    /// Plain text (the default).
    #[default]
    Text,
    /// An e-mail address (HTML `inputmode="email"`).
    Email,
    /// A phone number (HTML `inputmode="tel"`).
    Tel,
    /// A web address (HTML `inputmode="url"`).
    Url,
    /// Digits (HTML `inputmode="numeric"`).
    Numeric,
    /// A secret (HTML `type="password"`, `autocomplete="off"`): masked, no spellcheck, no autofill, no learning of the typed words.
    Password,
}

impl KeyboardKind {
    /// The word of the HTML standard (`email`, `tel`, ...): for descriptions and for the outer edge.
    pub fn word(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Numeric => "numeric",
            Self::Password => "password",
        }
    }
}

//! The name of an icon.
//!
//! Pattern: Value Object (parse, don't validate) - a freedesktop icon name (`document-new`): lower case letters, digits and `-`, never
//! empty. The picture itself comes from an icon set by this name; no picture is ever in code (CLAUDE.md 7a.9).

use std::fmt;

/// A freedesktop icon name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IconName(String);

/// Why a text is no icon name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconNameError(String);

impl fmt::Display for IconNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is no icon name (lower case, digits, `-`)", self.0)
    }
}

impl std::error::Error for IconNameError {}

impl IconName {
    /// The icon named `written`.
    ///
    /// # Errors
    /// [`IconNameError`] when it is empty or holds anything but lower case letters, digits and `-`.
    pub fn parse(written: &str) -> Result<Self, IconNameError> {
        let fine = !written.is_empty()
            && written
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if fine {
            Ok(Self(written.to_owned()))
        } else {
            Err(IconNameError(written.to_owned()))
        }
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

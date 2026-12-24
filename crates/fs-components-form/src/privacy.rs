//! Whether the words of a status message may leave the window.
//!
//! Pattern: Value Object — privacy is its own value beside the kind of a message ([`crate::status::Status`]), so a private
//! problem can be said as well as a private note.

/// Who may take the words of a message away (copy them).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Privacy {
    /// The words may be copied.
    #[default]
    Open,
    /// The words name something private: the copy affordance is never offered and nothing is copied.
    Private,
}

impl Privacy {
    /// Whether the copy affordance may be offered for words of this privacy.
    #[must_use]
    pub fn allows_copy(self) -> bool {
        matches!(self, Self::Open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_open_words_may_be_copied_and_open_is_the_default() {
        assert!(Privacy::default().allows_copy());
        assert!(!Privacy::Private.allows_copy());
    }
}

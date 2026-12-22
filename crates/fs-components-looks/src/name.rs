//! The name of a look: a complete word as a settings value names it, checked once at the edge.
//!
//! Pattern: Value Object under the Layer Supertype `CheckedName` of fs-types (parse, don't validate): kept exactly as written, a wrong
//! form is refused, never folded. The spelling is the one of the keys of `fs-kernel-registry`: lower-case letters, digits, `.`, `-`, `_`.

use std::fmt;

use fs_types::{CheckedName, TypeProblem};

/// The longest name of a look.
pub const LOOK_NAME_MAX: usize = 64;

/// The name of a look (`digits`, `analog`, `colour-icons`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookName(String);

impl CheckedName for LookName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > LOOK_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let plain = |b: u8| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
        };
        if !first.is_ascii_lowercase() || !text.bytes().all(plain) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LookName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

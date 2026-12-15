//! Why a view refuses.
//!
//! Pattern: Value Object – a closed, named reason; the caller shows or ignores it, nothing is thrown.

use std::fmt;

/// Why a `Viewport` or a value object of this crate said no.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A number that is not finite.
    NotANumber,
    /// A size or scale that is not above zero.
    NotPositive,
    /// Fit was asked with no point.
    NothingToFit,
    /// The holder has no view (Null Object).
    NoView,
    /// The data of the limits could not be read; says what is wrong.
    BadData(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotANumber => out.write_str("not a finite number"),
            Self::NotPositive => out.write_str("must be above zero"),
            Self::NothingToFit => out.write_str("nothing to fit"),
            Self::NoView => out.write_str("no view here"),
            Self::BadData(why) => write!(out, "bad viewport data: {why}"),
        }
    }
}

impl std::error::Error for Refusal {}

//! Why a number or a data file is not a value of a 2D view.
//!
//! Pattern: Value Object – a closed, named reason from the ONE edge where a value is made (parse, don't validate). Not a
//! refusal of an order: orders are answered with `Told`. (`fs_kernel_types::ValueProblem` has no numeric kind.)

use std::fmt;

/// Why a value of a 2D view could not be made.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewProblem {
    /// A number that is not finite.
    NotANumber,
    /// A size or scale that is not above zero.
    NotPositive,
    /// The data of the limits could not be read; says what is wrong.
    BadData(String),
}

impl fmt::Display for ViewProblem {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotANumber => out.write_str("not a finite number"),
            Self::NotPositive => out.write_str("must be above zero"),
            Self::BadData(why) => write!(out, "bad viewport data: {why}"),
        }
    }
}

impl std::error::Error for ViewProblem {}

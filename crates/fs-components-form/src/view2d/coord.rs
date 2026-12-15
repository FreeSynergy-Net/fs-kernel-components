//! The numbers of a view as objects: a coordinate, a size, a scale.
//!
//! Pattern: Value Object (parse, don't validate) – the check happens once at the edge; inside, every value is finite, so no
//! step of a view can end in a number that is not one.

use super::ViewProblem;

/// A finite coordinate or length along one axis (world units or pixels, by what holds it).
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Coord(f64);

impl Coord {
    /// The origin.
    pub const ZERO: Self = Self(0.0);

    /// A finite number, else [`ViewProblem::NotANumber`].
    ///
    /// # Errors
    /// `NotANumber` for NaN and infinities.
    pub fn new(value: f64) -> Result<Self, ViewProblem> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(ViewProblem::NotANumber)
        }
    }

    /// The result of arithmetic on finite values: NaN becomes 0, an overflow stays at the largest number.
    #[must_use]
    pub fn saturating(value: f64) -> Self {
        if value.is_nan() {
            Self::ZERO
        } else {
            Self(value.clamp(f64::MIN, f64::MAX))
        }
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

/// A length above zero (the size of a view in pixels).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Span(f64);

impl Span {
    /// A finite number above zero.
    ///
    /// # Errors
    /// `NotANumber` or `NotPositive`.
    pub fn new(value: f64) -> Result<Self, ViewProblem> {
        positive(value).map(Self)
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

/// Pixels per world unit, above zero.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Scale(f64);

impl Scale {
    /// A finite number above zero.
    ///
    /// # Errors
    /// `NotANumber` or `NotPositive`.
    pub fn new(value: f64) -> Result<Self, ViewProblem> {
        positive(value).map(Self)
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

/// How many zoom steps: positive in, negative out. The size of one step is data (`Limits`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Steps(i32);

impl Steps {
    /// `count` steps.
    #[must_use]
    pub fn new(count: i32) -> Self {
        Self(count)
    }

    /// The same number of steps the other way.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self(self.0.saturating_neg())
    }

    /// The count.
    #[must_use]
    pub fn get(self) -> i32 {
        self.0
    }
}

fn positive(value: f64) -> Result<f64, ViewProblem> {
    if !value.is_finite() {
        Err(ViewProblem::NotANumber)
    } else if value <= 0.0 {
        Err(ViewProblem::NotPositive)
    } else {
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_refuse() {
        assert_eq!(Coord::new(f64::NAN), Err(ViewProblem::NotANumber));
        assert_eq!(Scale::new(0.0), Err(ViewProblem::NotPositive));
        assert_eq!(Span::new(f64::INFINITY), Err(ViewProblem::NotANumber));
        assert_eq!(Coord::saturating(f64::NAN), Coord::ZERO);
        assert!(Coord::saturating(f64::INFINITY).get().is_finite());
        assert_eq!(Steps::new(i32::MIN).reversed().get(), i32::MAX);
    }
}

//! The zoom steps and limits of a view, read from data.
//!
//! Pattern: Value Object – the numbers a view obeys (step factor, scale range, fit margin); the default ships as data
//! (`data/viewport.toml`), a program or a profile may hand another set.

use super::{Scale, Steps, ViewProblem};

/// What a [`super::View2d`] obeys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    factor: f64,
    min: Scale,
    max: Scale,
    initial: Scale,
    padding: f64,
    single_point: Scale,
}

impl Limits {
    /// The default, from `data/viewport.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/viewport.toml")).expect("data/viewport.toml is valid")
    }

    /// Limits from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong (a factor not above 1, min above max, a negative padding).
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| bad(&e.to_string()))?;
        let number = |section: &str, key: &str| -> Result<f64, ViewProblem> {
            table
                .get(section)
                .and_then(|s| s.get(key))
                .and_then(toml::Value::as_float)
                .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a number")))
        };
        let scale = |section: &str, key: &str| Scale::new(number(section, key)?);
        let limits = Self {
            factor: number("zoom", "step_factor")?,
            min: scale("zoom", "min_scale")?,
            max: scale("zoom", "max_scale")?,
            initial: scale("zoom", "initial_scale")?,
            padding: number("fit", "padding")?,
            single_point: scale("fit", "single_point_scale")?,
        };
        if !(limits.factor.is_finite() && limits.factor > 1.0) {
            return Err(bad("zoom.step_factor must be above 1"));
        }
        if limits.min > limits.max {
            return Err(bad("zoom.min_scale is above zoom.max_scale"));
        }
        if !(limits.padding.is_finite() && limits.padding >= 0.0) {
            return Err(bad("fit.padding must be 0 or more"));
        }
        Ok(limits)
    }

    /// The nearest allowed scale to `wanted` (a number that is not one counts as the initial scale).
    #[must_use]
    pub fn clamp(&self, wanted: f64) -> Scale {
        if wanted.is_nan() {
            return self.initial_clamped();
        }
        let value = wanted.clamp(self.min.get(), self.max.get());
        Scale::new(value).unwrap_or(self.min)
    }

    /// The scale of `scale` after `steps` steps, kept inside the limits.
    #[must_use]
    pub fn stepped(&self, scale: Scale, steps: Steps) -> Scale {
        self.clamp(scale.get() * self.factor.powi(steps.get()))
    }

    /// The scale a new view starts at.
    #[must_use]
    pub fn initial_clamped(&self) -> Scale {
        self.clamp(self.initial.get())
    }

    /// The smallest scale.
    #[must_use]
    pub fn min(&self) -> Scale {
        self.min
    }

    /// The largest scale.
    #[must_use]
    pub fn max(&self) -> Scale {
        self.max
    }

    /// The scale of content with no size.
    #[must_use]
    pub fn single_point(&self) -> Scale {
        self.clamp(self.single_point.get())
    }

    /// The margin around fitted content, as a fraction of its size per side.
    #[must_use]
    pub fn padding(&self) -> f64 {
        self.padding
    }
}

fn bad(why: &str) -> ViewProblem {
    ViewProblem::BadData(why.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_data_is_valid_and_steps_clamp() {
        let limits = Limits::standard();
        assert!(limits.min() < limits.max());
        let far = limits.stepped(limits.initial_clamped(), Steps::new(10_000));
        assert_eq!(far, limits.max());
        let near = limits.stepped(limits.initial_clamped(), Steps::new(-10_000));
        assert_eq!(near, limits.min());
    }

    #[test]
    fn bad_data_names_the_problem() {
        assert!(matches!(
            Limits::parse("x = 1"),
            Err(ViewProblem::BadData(_))
        ));
        let swapped = include_str!("../../data/viewport.toml")
            .replace("min_scale = 0.05", "min_scale = 100.0");
        assert!(matches!(
            Limits::parse(&swapped),
            Err(ViewProblem::BadData(_))
        ));
    }
}

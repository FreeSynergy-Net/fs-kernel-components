//! The least and the most a column may be wide.
//!
//! Pattern: Value Object with data defaults – the numbers are `data/columns.toml`, never code; a caller may give its own.

use super::LayoutProblem;
use crate::table::kind::ColumnWidth;

/// Pattern: Value Object – the bounds a person's width is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidthLimits {
    least: ColumnWidth,
    most: ColumnWidth,
    fallback: ColumnWidth,
}

impl WidthLimits {
    /// These bounds.
    ///
    /// # Errors
    /// [`LayoutProblem::BadLimits`] if `least` is above `most`.
    pub fn new(
        least: ColumnWidth,
        most: ColumnWidth,
        fallback: ColumnWidth,
    ) -> Result<Self, LayoutProblem> {
        if least.pixels() > most.pixels() {
            return Err(LayoutProblem::BadLimits);
        }
        let held = fallback.pixels().clamp(least.pixels(), most.pixels());
        Ok(Self {
            least,
            most,
            fallback: ColumnWidth::of(held).unwrap_or(least),
        })
    }

    /// The limits of the shipped data file.
    ///
    /// # Panics
    /// Never for the shipped file (a kit row reads it).
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/columns.toml")).expect("data/columns.toml is valid")
    }

    /// The limits of the text of a data file.
    ///
    /// # Errors
    /// [`LayoutProblem::BadData`] naming what is missing; [`LayoutProblem::BadLimits`] for least above most.
    pub fn parse(text: &str) -> Result<Self, LayoutProblem> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| LayoutProblem::BadData(e.to_string()))?;
        let width = |name: &str| {
            table
                .get("width")
                .and_then(|w| w.get(name))
                .and_then(toml::Value::as_integer)
                .and_then(|n| u16::try_from(n).ok())
                .and_then(ColumnWidth::of)
                .ok_or_else(|| LayoutProblem::BadData(format!("width.{name}")))
        };
        Self::new(width("least")?, width("most")?, width("fallback")?)
    }

    /// The least width.
    #[must_use]
    pub fn least(&self) -> ColumnWidth {
        self.least
    }

    /// The width of a column nobody sized.
    #[must_use]
    pub fn fallback(&self) -> ColumnWidth {
        self.fallback
    }

    /// The most width.
    #[must_use]
    pub fn most(&self) -> ColumnWidth {
        self.most
    }

    /// `width` held between the bounds.
    #[must_use]
    pub fn clamp(&self, width: ColumnWidth) -> ColumnWidth {
        let held = width
            .pixels()
            .clamp(self.least.pixels(), self.most.pixels());
        ColumnWidth::of(held).unwrap_or(self.least)
    }
}

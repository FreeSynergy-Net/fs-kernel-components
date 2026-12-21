//! The data of the priority rule of a table that is too narrow for its words.
//!
//! Pattern: Value Object with data defaults – the numbers are the section `fit` of `data/columns.toml`, never code.

/// Pattern: Value Object – the priority rule of a table that is too narrow for its words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FitRules {
    /// The widest a column that is not the flexible one keeps as its natural width, in pixels.
    pub(crate) keep_up_to: f32,
    /// The least the flexible column should get before a column is dropped, in pixels.
    pub(crate) flex_least: f32,
    /// The most lines a cell shows before its text ends in an ellipsis.
    pub(crate) max_lines: usize,
    /// How many columns from the start are never dropped.
    pub(crate) keep_first: usize,
}

impl FitRules {
    /// The rules of the shipped data file.
    ///
    /// # Panics
    /// Never for the shipped file (a test reads it).
    pub(crate) fn standard() -> Self {
        static RULES: std::sync::OnceLock<FitRules> = std::sync::OnceLock::new();
        *RULES.get_or_init(|| {
            Self::parse(include_str!("../data/columns.toml")).expect("data/columns.toml has `fit`")
        })
    }

    /// The rules of the text of a data file, `None` if a number of the section `fit` is missing.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let table: toml::Table = text.parse().ok()?;
        let fit = table.get("fit")?;
        let number = |name: &str| fit.get(name)?.as_integer();
        #[allow(clippy::cast_precision_loss)]
        let pixels = |name: &str| number(name).map(|n| n as f32);
        Some(Self {
            keep_up_to: pixels("keep_up_to")?,
            flex_least: pixels("flex_least")?,
            max_lines: usize::try_from(number("max_lines")?).ok()?.max(1),
            keep_first: usize::try_from(number("keep_first")?).ok()?,
        })
    }
}

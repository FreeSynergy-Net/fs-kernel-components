//! Reading the data files of a canvas.
//!
//! Pattern: Facade over `toml` – the one place where a data file's numbers and words are read and named when they are wrong.

use fs_components_form::view2d::{Span, ViewProblem};

/// The problem of a data file.
pub(crate) fn bad(why: &str) -> ViewProblem {
    ViewProblem::BadData(why.to_owned())
}

/// The table of a data file.
pub(crate) fn parse(text: &str) -> Result<toml::Table, ViewProblem> {
    text.parse()
        .map_err(|e: toml::de::Error| bad(&e.to_string()))
}

/// A length above zero `section.key` (a whole number in the file is fine).
pub(crate) fn span(table: &toml::Table, section: &str, key: &str) -> Result<Span, ViewProblem> {
    let value = table.get(section).and_then(|s| s.get(key));
    let number = value
        .and_then(toml::Value::as_float)
        .or_else(|| {
            value
                .and_then(toml::Value::as_integer)
                .and_then(|n| i32::try_from(n).ok())
                .map(f64::from)
        })
        .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a number")))?;
    Span::new(number)
}

/// A word `section.key`.
pub(crate) fn word<'a>(
    table: &'a toml::Table,
    section: &str,
    key: &str,
) -> Result<&'a str, ViewProblem> {
    table
        .get(section)
        .and_then(|s| s.get(key))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a word")))
}

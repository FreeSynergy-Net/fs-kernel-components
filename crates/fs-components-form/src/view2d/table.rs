//! Reading the data files of a view.
//!
//! Pattern: Facade over `toml` – the ONE public reader of data tables (form and canvas read through it); the one place where a data file's numbers and words are read and named when they are wrong.

use super::{Span, ViewProblem};

/// The problem of a data file.
pub fn bad(why: &str) -> ViewProblem {
    ViewProblem::BadData(why.to_owned())
}

/// The table of a data file.
///
/// # Errors
/// `BadData` when the text is not valid toml.
pub fn parse(text: &str) -> Result<toml::Table, ViewProblem> {
    text.parse()
        .map_err(|e: toml::de::Error| bad(&e.to_string()))
}

/// A number `section.key`; a whole number in the file (`spacing = 50`) is a number too.
///
/// # Errors
/// `BadData` when it is missing or not a number.
pub fn number(table: &toml::Table, section: &str, key: &str) -> Result<f64, ViewProblem> {
    let value = table.get(section).and_then(|s| s.get(key));
    value
        .and_then(toml::Value::as_float)
        .or_else(|| {
            value
                .and_then(toml::Value::as_integer)
                .and_then(|n| i32::try_from(n).ok())
                .map(f64::from)
        })
        .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a number")))
}

/// A length above zero `section.key`.
///
/// # Errors
/// `BadData` when it is missing or not a number, `NotPositive` when it is not above zero.
pub fn span(table: &toml::Table, section: &str, key: &str) -> Result<Span, ViewProblem> {
    Span::new(number(table, section, key)?)
}

/// A word `section.key`.
///
/// # Errors
/// `BadData` when it is missing or not a word.
pub fn word<'a>(table: &'a toml::Table, section: &str, key: &str) -> Result<&'a str, ViewProblem> {
    table
        .get(section)
        .and_then(|s| s.get(key))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a word")))
}

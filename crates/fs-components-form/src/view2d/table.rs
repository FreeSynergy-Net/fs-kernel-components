//! Reading the data files of a view.
//!
//! Pattern: Facade over `toml` – the one place where a data file's numbers and words are read and named when they are wrong.

use super::ViewProblem;

/// The problem of a data file.
pub(crate) fn bad(why: &str) -> ViewProblem {
    ViewProblem::BadData(why.to_owned())
}

/// The table of a data file.
pub(crate) fn parse(text: &str) -> Result<toml::Table, ViewProblem> {
    text.parse()
        .map_err(|e: toml::de::Error| bad(&e.to_string()))
}

/// A number `section.key`.
pub(crate) fn number(table: &toml::Table, section: &str, key: &str) -> Result<f64, ViewProblem> {
    table
        .get(section)
        .and_then(|s| s.get(key))
        .and_then(toml::Value::as_float)
        .ok_or_else(|| bad(&format!("{section}.{key} is missing or not a number")))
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

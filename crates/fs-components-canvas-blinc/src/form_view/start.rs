//! What a canvas over a form starts with.
//!
//! Pattern: Value Object (data) – the size of the first view, read once from `data/form_view.toml`.

use fs_components_form::view2d::{Extent, Limits, View2d};

const DATA: &str = include_str!("../../data/form_view.toml");

/// Pattern: Value Object – the start data.
pub(crate) struct Start {
    table: toml::Table,
}

impl Start {
    /// The data shipped with the crate.
    ///
    /// # Panics
    /// Never: the file is read by a test.
    pub(crate) fn standard() -> Self {
        Self {
            table: DATA.parse().expect("data/form_view.toml is valid"),
        }
    }

    fn number(&self, name: &str) -> f64 {
        self.table
            .get("start")
            .and_then(|t| t.get(name))
            .and_then(toml::Value::as_float)
            .expect("a number in data/form_view.toml")
    }

    /// The view before the first drawing (the widget puts the real size in).
    pub(crate) fn view(&self) -> View2d {
        View2d::new(
            Extent::new(self.number("width"), self.number("height")).expect("a size"),
            Limits::standard(),
        )
    }

    /// The gesture slots listed under `[<section>] slots` of the data.
    pub(crate) fn slots(&self, section: &str) -> Vec<String> {
        self.table
            .get(section)
            .and_then(|t| t.get("slots"))
            .and_then(toml::Value::as_array)
            .expect("a slot list in data/form_view.toml")
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    }
}

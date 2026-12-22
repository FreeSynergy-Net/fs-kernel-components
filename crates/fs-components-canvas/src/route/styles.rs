//! The styles of connector a canvas can use.
//!
//! Pattern: Registry (from data) – the name words of `data/edges.toml` and the object of each; the default style is data, a
//! host may hand another one by name.

use std::sync::Arc;

use fs_components_form::view2d::table::{bad, number, parse, word};
use fs_components_form::view2d::{Span, ViewProblem};
use fs_kernel_types::contract_name::CheckedName;

use super::{Bezier, EdgeRoute, Straight};
use crate::EdgeStyle;

/// Pattern: Registry – the styles by name, the default and the flatness of a curve.
pub struct EdgeStyles {
    styles: Vec<Arc<dyn EdgeRoute>>,
    names: Vec<EdgeStyle>,
    default: usize,
    tolerance: Span,
}

impl EdgeStyles {
    /// The default, from `data/edges.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/edges.toml")).expect("data/edges.toml is valid")
    }

    /// From the text of a data file; every style word must name an object that is known.
    ///
    /// # Errors
    /// `BadData` naming what is wrong: no styles, an unknown style word, a default that is not among them.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let known: Vec<Arc<dyn EdgeRoute>> =
            vec![Arc::new(Straight), Arc::new(Bezier::parse(text)?)];
        let names: Vec<EdgeStyle> = table
            .get("edges")
            .and_then(|e| e.get("styles"))
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("edges.styles is missing"))?
            .iter()
            .filter_map(|w| w.as_str().and_then(|w| EdgeStyle::parse(w).ok()))
            .collect();
        let styles = names
            .iter()
            .map(|name| {
                known
                    .iter()
                    .find(|route| route.style() == *name)
                    .cloned()
                    .ok_or_else(|| bad(&format!("unknown edge style {name}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let default = EdgeStyle::parse(word(&table, "edges", "style")?)
            .map_err(|_| bad("edges.style is no word"))?;
        let default = names
            .iter()
            .position(|name| *name == default)
            .ok_or_else(|| bad("edges.style is not one of edges.styles"))?;
        Ok(Self {
            styles,
            names,
            default,
            tolerance: Span::new(number(&table, "flatten", "tolerance_pixels")?)?,
        })
    }

    /// The style of this name.
    #[must_use]
    pub fn named(&self, name: &EdgeStyle) -> Option<Arc<dyn EdgeRoute>> {
        self.names
            .iter()
            .position(|n| n == name)
            .map(|i| Arc::clone(&self.styles[i]))
    }

    /// The default style (the data's choice).
    #[must_use]
    pub fn default_route(&self) -> Arc<dyn EdgeRoute> {
        Arc::clone(&self.styles[self.default])
    }

    /// The style words that can be chosen.
    #[must_use]
    pub fn names(&self) -> &[EdgeStyle] {
        &self.names
    }

    /// How far (pixels) a curve may be from its pieces.
    #[must_use]
    pub fn tolerance(&self) -> Span {
        self.tolerance
    }
}

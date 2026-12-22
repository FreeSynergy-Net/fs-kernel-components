//! No background.
//!
//! Pattern: Null Object (a kind of `Backdrop`) – the answer when a canvas wants nothing behind its items.

use fs_kernel_types::contract_name::CheckedName;

use super::{Backdrop, BackdropName, Drawn};
use crate::projection::Projection;
use crate::view2d::{View2d, ViewProblem, bad, parse, word};

/// A canvas with an empty background.
#[derive(Clone, Debug, PartialEq)]
pub struct NoBackdrop {
    name: BackdropName,
}

impl NoBackdrop {
    /// The default, from `data/backdrop.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/backdrop.toml")).expect("data/backdrop.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let name = BackdropName::parse(word(&parse(text)?, "none", "name")?)
            .map_err(|e| bad(&format!("none.name: {e:?}")))?;
        Ok(Self { name })
    }
}

impl Backdrop for NoBackdrop {
    fn name(&self) -> &BackdropName {
        &self.name
    }

    fn plan(&self, _view: &View2d, _projection: &dyn Projection) -> Drawn {
        Drawn::Nothing
    }
}

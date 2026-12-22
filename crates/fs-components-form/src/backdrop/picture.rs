//! A picture behind the items.
//!
//! Pattern: Strategy (a kind of `Backdrop`) – a named picture placed on a box of the world; the host fetches and draws it.

use fs_kernel_types::contract_name::CheckedName;

use super::{Backdrop, BackdropName, Drawn, PictureName, Placed};
use crate::projection::Projection;
use crate::view2d::{Bounds, View2d, ViewProblem, bad, parse, word};

/// One picture on a box of the canvas's world.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureBackdrop {
    name: BackdropName,
    picture: PictureName,
    placed: Bounds,
}

impl PictureBackdrop {
    /// `picture` placed on `placed`, the kind's name from `data/backdrop.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard(picture: PictureName, placed: Bounds) -> Self {
        Self::parse(include_str!("../../data/backdrop.toml"), picture, placed)
            .expect("data/backdrop.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong.
    pub fn parse(text: &str, picture: PictureName, placed: Bounds) -> Result<Self, ViewProblem> {
        let name = BackdropName::parse(word(&parse(text)?, "picture", "name")?)
            .map_err(|e| bad(&format!("picture.name: {e:?}")))?;
        Ok(Self {
            name,
            picture,
            placed,
        })
    }
}

impl Backdrop for PictureBackdrop {
    fn name(&self) -> &BackdropName {
        &self.name
    }

    fn plan(&self, view: &View2d, projection: &dyn Projection) -> Drawn {
        Drawn::Picture(Placed {
            picture: self.picture.clone(),
            from: projection.to_screen(view, self.placed.min()),
            to: projection.to_screen(view, self.placed.max()),
        })
    }
}

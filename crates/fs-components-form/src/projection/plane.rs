//! The plane: a linear projection, the identity by default.
//!
//! Pattern: Strategy (a kind of `Projection`) – plane = (world - origin) x unit. The defaults are data (`data/projection.toml`).

use fs_kernel_types::contract_name::CheckedName;

use super::{Projection, ProjectionName};
use crate::view2d::{Coord, Point, Scale, ViewProblem, bad, number, parse, word};

/// A linear projection for whiteboards and other flat canvases.
#[derive(Clone, Debug, PartialEq)]
pub struct Plane {
    name: ProjectionName,
    unit: Scale,
    origin: Point,
}

impl Plane {
    /// The default, from `data/projection.toml` (the identity).
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/projection.toml"))
            .expect("data/projection.toml is valid")
    }

    /// A plane from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong; `NotPositive` for a unit that is not above zero.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let name = ProjectionName::parse(word(&table, "plane", "name")?)
            .map_err(|e| bad(&format!("plane.name: {e:?}")))?;
        Ok(Self {
            name,
            unit: Scale::new(number(&table, "plane", "unit")?)?,
            origin: Point::new(
                number(&table, "plane", "origin_x")?,
                number(&table, "plane", "origin_y")?,
            )?,
        })
    }
}

impl Projection for Plane {
    fn name(&self) -> &ProjectionName {
        &self.name
    }

    fn to_plane(&self, world: Point) -> Point {
        let unit = self.unit.get();
        Point::of(
            Coord::saturating((world.x().get() - self.origin.x().get()) * unit),
            Coord::saturating((world.y().get() - self.origin.y().get()) * unit),
        )
    }

    fn to_world(&self, plane: Point) -> Point {
        let unit = self.unit.get();
        Point::of(
            Coord::saturating(plane.x().get() / unit + self.origin.x().get()),
            Coord::saturating(plane.y().get() / unit + self.origin.y().get()),
        )
    }
}

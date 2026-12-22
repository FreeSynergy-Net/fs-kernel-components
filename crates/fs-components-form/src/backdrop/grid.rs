//! A grid behind the items.
//!
//! Pattern: Strategy (a kind of `Backdrop`) – lines at multiples of a spacing in the world; when the view is so far out that
//! more than the most lines would fit, the spacing grows by a factor until they do. Spacing and limits are data.

use fs_kernel_types::contract_name::CheckedName;

use super::{Backdrop, BackdropName, Drawn, Line};
use crate::projection::Projection;
use crate::view2d::{
    Bounds, Coord, Pixel, Point, Span, View2d, ViewProblem, bad, number, parse, word,
};

/// How often the spacing may grow before the grid gives up (it then draws what fits).
const MOST_GROWTHS: u32 = 64;

/// Lines at a fixed spacing.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    name: BackdropName,
    spacing: Span,
    most_lines: u32,
    coarsen: f64,
}

impl Grid {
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
    /// `BadData` naming what is wrong (a spacing not above zero, `max_lines` not a whole number, a `coarsen` not above 1).
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let name = BackdropName::parse(word(&table, "grid", "name")?)
            .map_err(|e| bad(&format!("grid.name: {e:?}")))?;
        let most = number(&table, "grid", "max_lines")?;
        let coarsen = number(&table, "grid", "coarsen")?;
        if !(most.is_finite() && most >= 1.0 && most.fract() == 0.0 && most <= f64::from(u32::MAX))
        {
            return Err(bad("grid.max_lines must be a whole number, 1 or more"));
        }
        if !(coarsen.is_finite() && coarsen > 1.0) {
            return Err(bad("grid.coarsen must be above 1"));
        }
        Ok(Self {
            name,
            spacing: Span::new(number(&table, "grid", "spacing")?)?,
            most_lines: whole(most),
            coarsen,
        })
    }

    /// The spacing for a view of `width` x `height` world units: the data's, grown until at most `most_lines` fit.
    fn spacing_for(&self, width: f64, height: f64) -> f64 {
        let mut spacing = self.spacing.get();
        for _ in 0..MOST_GROWTHS {
            if (width + height) / spacing <= f64::from(self.most_lines) {
                break;
            }
            spacing *= self.coarsen;
        }
        spacing
    }

    fn lines_at(
        &self,
        seen: Bounds,
        spacing: f64,
        view: &View2d,
        to: &dyn Projection,
    ) -> Vec<Line> {
        let (low, high) = (seen.min(), seen.max());
        let place = |x: f64, y: f64| {
            to.to_screen(view, Point::of(Coord::saturating(x), Coord::saturating(y)))
        };
        let most = usize::try_from(self.most_lines).unwrap_or(usize::MAX);
        let across = ticks(low.x().get(), high.x().get(), spacing, most).map(|x| Line {
            from: place(x, low.y().get()),
            to: place(x, high.y().get()),
        });
        let down = ticks(low.y().get(), high.y().get(), spacing, most).map(|y| Line {
            from: place(low.x().get(), y),
            to: place(high.x().get(), y),
        });
        across.chain(down).collect()
    }
}

/// A number checked to be whole, 1 or more and within `u32`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole(checked: f64) -> u32 {
    checked as u32
}

/// The multiples of `step` from `low` to `high`, at most `most` of them.
fn ticks(low: f64, high: f64, step: f64, most: usize) -> impl Iterator<Item = f64> {
    let first = (low / step).ceil();
    std::iter::successors(Some(first), |k| Some(k + 1.0))
        .map(move |k| k * step)
        .take_while(move |at| *at <= high)
        .take(most)
}

impl Backdrop for Grid {
    fn name(&self) -> &BackdropName {
        &self.name
    }

    fn plan(&self, view: &View2d, projection: &dyn Projection) -> Drawn {
        let corner = |x: f64, y: f64| {
            projection.world_at(view, Pixel::of(Coord::saturating(x), Coord::saturating(y)))
        };
        let extent = view.extent();
        let seen = Bounds::between(
            corner(0.0, 0.0),
            corner(extent.width().get(), extent.height().get()),
        );
        let spacing = self.spacing_for(seen.width().get(), seen.height().get());
        Drawn::Lines(self.lines_at(seen, spacing, view, projection))
    }
}

//! The curved connector.
//!
//! Pattern: Strategy (a kind of `EdgeRoute`) – a cubic curve that leaves the border of each item straight out of the side it
//! sits on, with a control offset that is a data share of the distance; cut into short pieces within the tolerance.

use fs_components_form::view2d::table::{number, parse};
use fs_components_form::view2d::{Bounds, Span, ViewProblem};
use fs_kernel_types::contract_name::CheckedName;

use super::EdgeRoute;
use super::ends::{Xy, point, reach};
use crate::{Course, EdgeStyle, Ends};

/// The most pieces one curve is cut into.
const MOST_PIECES: f64 = 128.0;

/// The style `bezier`.
pub struct Bezier {
    control: f64,
}

impl Bezier {
    /// The default, from `data/edges.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../../data/edges.toml")).expect("data/edges.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` when `bezier.control` is missing or not above zero.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let control = number(&parse(text)?, "bezier", "control")?;
        if control > 0.0 {
            Ok(Self { control })
        } else {
            Err(ViewProblem::NotPositive)
        }
    }
}

fn at(curve: &[Xy; 4], t: f64) -> Xy {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    let sum = |pick: fn(&Xy) -> f64| curve.iter().zip(w).map(|(p, w)| pick(p) * w).sum();
    (sum(|p| p.0), sum(|p| p.1))
}

impl EdgeRoute for Bezier {
    fn style(&self) -> EdgeStyle {
        EdgeStyle::parse("bezier").expect("a fixed word")
    }

    fn course(&self, from: &Bounds, to: &Bounds, ends: Ends, flatness: Span) -> Course {
        let r = reach(from, to, ends);
        let (p0, p3) = (r.start.at, r.end.at);
        let offset = (p3.0 - p0.0).hypot(p3.1 - p0.1) * self.control;
        let p1 = (
            r.start.out.0.mul_add(offset, p0.0),
            r.start.out.1.mul_add(offset, p0.1),
        );
        let p2 = (
            r.end.out.0.mul_add(offset, p3.0),
            r.end.out.1.mul_add(offset, p3.1),
        );
        let curve = [p0, p1, p2, p3];
        // The pieces: the bend of the control polygon says how many keep the curve within the tolerance.
        let bend = (p0.0 - 2.0 * p1.0 + p2.0)
            .hypot(p0.1 - 2.0 * p1.1 + p2.1)
            .max((p1.0 - 2.0 * p2.0 + p3.0).hypot(p1.1 - 2.0 * p2.1 + p3.1));
        let pieces = (0.75 * bend / flatness.get())
            .sqrt()
            .ceil()
            .clamp(2.0, MOST_PIECES);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = pieces as u32;
        let points = (0..=steps)
            .map(|i| point(at(&curve, f64::from(i) / pieces)))
            .collect();
        let heading = if (p2.0 - p3.0).hypot(p2.1 - p3.1) > f64::EPSILON {
            p2
        } else {
            p0
        };
        Course::new(points, point(heading))
    }
}

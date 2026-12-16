//! The way of one connector.
//!
//! Pattern: Value Object – the points of the path (the curve already cut into short straight pieces within the tolerance),
//! and the point the arrow head comes from; in world coordinates.

use fs_components_form::view2d::{Point, Span};

/// Pattern: Value Object – a path from the first to the last point, and where its end tangent comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    points: Vec<Point>,
    heading: Point,
}

impl Course {
    /// A course through `points` (at least two; fewer are filled up with the one point) whose arrow head leans away from
    /// `heading`.
    #[must_use]
    pub fn new(mut points: Vec<Point>, heading: Point) -> Self {
        while points.len() < 2 {
            let at = points.first().copied().unwrap_or(heading);
            points.push(at);
        }
        Self { points, heading }
    }

    /// The path.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// Where the course starts.
    #[must_use]
    pub fn start(&self) -> Point {
        self.points[0]
    }

    /// Where the course ends (the tip of the arrow).
    #[must_use]
    pub fn end(&self) -> Point {
        self.points[self.points.len() - 1]
    }

    /// The point the end tangent comes from: the arrow points from here to the end.
    #[must_use]
    pub fn heading(&self) -> Point {
        self.heading
    }

    /// Whether `at` is within `reach` of the path.
    #[must_use]
    pub fn passes_within(&self, at: Point, reach: Span) -> bool {
        self.points
            .windows(2)
            .any(|pair| distance(at, pair[0], pair[1]) <= reach.get())
    }
}

/// The distance from `at` to the segment `a`-`b`.
fn distance(at: Point, a: Point, b: Point) -> f64 {
    let (ax, ay) = (a.x().get(), a.y().get());
    let (dx, dy) = (b.x().get() - ax, b.y().get() - ay);
    let length = dx.mul_add(dx, dy * dy);
    let along = if length == 0.0 {
        0.0
    } else {
        ((at.x().get() - ax).mul_add(dx, (at.y().get() - ay) * dy) / length).clamp(0.0, 1.0)
    };
    (at.x().get() - dx.mul_add(along, ax)).hypot(at.y().get() - dy.mul_add(along, ay))
}

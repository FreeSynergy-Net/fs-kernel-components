//! Points, offsets and boxes of a view.
//!
//! Pattern: Value Object – immutable, always finite; world points and screen pixels are different types so they are never mixed.

use super::{Coord, ViewProblem};

/// A place in the world.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    x: Coord,
    y: Coord,
}

impl Point {
    /// A place; both numbers must be finite.
    ///
    /// # Errors
    /// `NotANumber`.
    pub fn new(x: f64, y: f64) -> Result<Self, ViewProblem> {
        Ok(Self::of(Coord::new(x)?, Coord::new(y)?))
    }

    /// A place from coordinates already checked.
    #[must_use]
    pub fn of(x: Coord, y: Coord) -> Self {
        Self { x, y }
    }

    /// Along x.
    #[must_use]
    pub fn x(self) -> Coord {
        self.x
    }

    /// Along y (downwards on the screen).
    #[must_use]
    pub fn y(self) -> Coord {
        self.y
    }

    /// This place moved by `by`.
    #[must_use]
    pub fn moved(self, by: Offset) -> Self {
        Self::of(
            Coord::saturating(self.x.get() + by.dx.get()),
            Coord::saturating(self.y.get() + by.dy.get()),
        )
    }
}

/// A step between two places (world units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Offset {
    dx: Coord,
    dy: Coord,
}

impl Offset {
    /// A step; both numbers must be finite.
    ///
    /// # Errors
    /// `NotANumber`.
    pub fn new(dx: f64, dy: f64) -> Result<Self, ViewProblem> {
        Ok(Self::of(Coord::new(dx)?, Coord::new(dy)?))
    }

    /// A step from coordinates already checked.
    #[must_use]
    pub fn of(dx: Coord, dy: Coord) -> Self {
        Self { dx, dy }
    }

    /// Along x.
    #[must_use]
    pub fn dx(self) -> Coord {
        self.dx
    }

    /// Along y.
    #[must_use]
    pub fn dy(self) -> Coord {
        self.dy
    }

    /// The same step the other way.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self::of(
            Coord::saturating(-self.dx.get()),
            Coord::saturating(-self.dy.get()),
        )
    }
}

/// A place on the screen of the view, in pixels from its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pixel {
    x: Coord,
    y: Coord,
}

impl Pixel {
    /// A pixel position; both numbers must be finite.
    ///
    /// # Errors
    /// `NotANumber`.
    pub fn new(x: f64, y: f64) -> Result<Self, ViewProblem> {
        Ok(Self::of(Coord::new(x)?, Coord::new(y)?))
    }

    /// From coordinates already checked.
    #[must_use]
    pub fn of(x: Coord, y: Coord) -> Self {
        Self { x, y }
    }

    /// Across.
    #[must_use]
    pub fn x(self) -> Coord {
        self.x
    }

    /// Down.
    #[must_use]
    pub fn y(self) -> Coord {
        self.y
    }
}

/// The box around a set of places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    /// The smallest box holding all `points`; `None` for no point.
    #[must_use]
    pub fn around(points: &[Point]) -> Option<Self> {
        let first = points.first()?;
        let mut bounds = Self {
            min: *first,
            max: *first,
        };
        for point in points {
            bounds.min = Point::of(bounds.min.x.min(point.x), bounds.min.y.min(point.y));
            bounds.max = Point::of(bounds.max.x.max(point.x), bounds.max.y.max(point.y));
        }
        Some(bounds)
    }

    /// The box between two corners, in any order.
    #[must_use]
    pub fn between(a: Point, b: Point) -> Self {
        Self::around(&[a, b]).unwrap_or(Self { min: a, max: a })
    }

    /// The corner with the smallest numbers.
    #[must_use]
    pub fn min(&self) -> Point {
        self.min
    }

    /// The corner with the largest numbers.
    #[must_use]
    pub fn max(&self) -> Point {
        self.max
    }

    /// The middle.
    #[must_use]
    pub fn centre(&self) -> Point {
        Point::of(
            Coord::saturating(self.min.x.get() / 2.0 + self.max.x.get() / 2.0),
            Coord::saturating(self.min.y.get() / 2.0 + self.max.y.get() / 2.0),
        )
    }

    /// Width in world units (0 or more).
    #[must_use]
    pub fn width(&self) -> Coord {
        Coord::saturating(self.max.x.get() - self.min.x.get())
    }

    /// Height in world units (0 or more).
    #[must_use]
    pub fn height(&self) -> Coord {
        Coord::saturating(self.max.y.get() - self.min.y.get())
    }

    /// Is the place inside (edges count)?
    #[must_use]
    pub fn contains(&self, at: Point) -> bool {
        at.x >= self.min.x && at.x <= self.max.x && at.y >= self.min.y && at.y <= self.max.y
    }

    /// The nearest place inside the box.
    #[must_use]
    pub fn clamp(&self, at: Point) -> Point {
        Point::of(
            at.x.max(self.min.x).min(self.max.x),
            at.y.max(self.min.y).min(self.max.y),
        )
    }
}

impl Coord {
    fn min(self, other: Self) -> Self {
        if other < self { other } else { self }
    }

    fn max(self, other: Self) -> Self {
        if other > self { other } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_holds_its_points() {
        let points = [
            Point::new(3.0, -1.0).unwrap(),
            Point::new(-2.0, 4.0).unwrap(),
        ];
        let bounds = Bounds::around(&points).unwrap();
        assert!(points.iter().all(|p| bounds.contains(*p)));
        assert!((bounds.width().get() - 5.0).abs() < 1e-12);
        assert!(Bounds::around(&[]).is_none());
        let out = Point::new(100.0, 0.0).unwrap();
        assert!(bounds.contains(bounds.clamp(out)));
    }
}

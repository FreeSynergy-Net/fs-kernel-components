//! The state of a 2D view: where it looks, how big things are, what it may show.
//!
//! Pattern: State (immutable value) – `View2d` is one value; every step returns the next one. The logic of pan, zoom and
//! fit is written here once; every `Viewport` holder only keeps the current value.

use super::{Bounds, Coord, Limits, Offset, Pixel, Point, Scale, Span, Steps, ViewProblem};

/// The size of the view on the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
    width: Span,
    height: Span,
}

impl Extent {
    /// A size; both sides above zero.
    ///
    /// # Errors
    /// `NotANumber` or `NotPositive`.
    pub fn new(width: f64, height: f64) -> Result<Self, ViewProblem> {
        Ok(Self {
            width: Span::new(width)?,
            height: Span::new(height)?,
        })
    }

    /// Across.
    #[must_use]
    pub fn width(&self) -> Span {
        self.width
    }

    /// Down.
    #[must_use]
    pub fn height(&self) -> Span {
        self.height
    }
}

/// Whether a fit shows everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Every point is inside the view.
    Whole,
    /// The limits (scale or bounds) stop it: some point may lie outside.
    Partial,
}

/// Centre, scale, extent and the limits of one 2D view. The numbers are f64 (a view is a screen matter); stored canvas
/// positions stay exact decimals and become a [`Point`] at the edge, once. `bounds` limit only the centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View2d {
    centre: Point,
    scale: Scale,
    extent: Extent,
    limits: Limits,
    bounds: Option<Bounds>,
}

impl View2d {
    /// A view of `extent` pixels looking at the origin at the initial scale of `limits`; no world bounds.
    #[must_use]
    pub fn new(extent: Extent, limits: Limits) -> Self {
        Self {
            centre: Point::default(),
            scale: limits.initial_clamped(),
            extent,
            limits,
            bounds: None,
        }
    }

    /// The same view that may not look beyond `bounds` (the centre is kept inside).
    #[must_use]
    pub fn bounded(mut self, bounds: Option<Bounds>) -> Self {
        self.bounds = bounds;
        self.centre = self.keep_inside(self.centre);
        self
    }

    /// The world place in the middle of the view.
    #[must_use]
    pub fn centre(&self) -> Point {
        self.centre
    }

    /// Pixels per world unit.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// The size on the screen.
    #[must_use]
    pub fn extent(&self) -> Extent {
        self.extent
    }

    /// The limits this view obeys.
    #[must_use]
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// The box the centre may not leave, if any.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }

    /// The same view with another size on the screen (the window was resized); centre and scale stay.
    #[must_use]
    pub fn resized(&self, extent: Extent) -> Self {
        Self { extent, ..*self }
    }

    /// Moved by `by` world units (the centre stays inside the bounds, if there are any).
    #[must_use]
    pub fn panned(&self, by: Offset) -> Self {
        Self {
            centre: self.keep_inside(self.centre.moved(by)),
            ..*self
        }
    }

    /// The same view looking at `centre` at `scale` (clamped to the limits; the centre kept inside the bounds).
    #[must_use]
    pub fn looking_at(&self, centre: Point, scale: Scale) -> Self {
        Self {
            centre: self.keep_inside(centre),
            scale: self.limits.clamp(scale.get()),
            ..*self
        }
    }

    /// Zoomed `steps` around the centre; the scale stays inside the limits.
    #[must_use]
    pub fn zoomed(&self, steps: Steps) -> Self {
        Self {
            scale: self.limits.stepped(self.scale, steps),
            ..*self
        }
    }

    /// Zoomed `steps` so the world place under `anchor` stays under it (wheel, pinch).
    #[must_use]
    pub fn zoomed_at(&self, steps: Steps, anchor: Pixel) -> Self {
        let kept = self.to_world(anchor);
        let scale = self.limits.stepped(self.scale, steps);
        let from_middle = self.offset_from_middle(anchor);
        let centre = Point::of(
            Coord::saturating(kept.x().get() - from_middle.0 / scale.get()),
            Coord::saturating(kept.y().get() - from_middle.1 / scale.get()),
        );
        Self {
            centre: self.keep_inside(centre),
            scale,
            ..*self
        }
    }

    /// The view that shows every one of `points` whole, with the margin of the limits. When the limits stop the scale short
    /// of that, the view is the nearest the limits allow and the answer says [`Shown::Partial`]. `None` for no point.
    #[must_use]
    pub fn fitted(&self, points: &[Point]) -> Option<(Self, Shown)> {
        let bounds = Bounds::around(points)?;
        let grow = 1.0 + 2.0 * self.limits.padding();
        let (width, height) = (bounds.width().get() * grow, bounds.height().get() * grow);
        let along = |room: Span, content: f64| {
            if content > 0.0 {
                room.get() / content
            } else {
                f64::INFINITY
            }
        };
        let wanted = along(self.extent.width, width).min(along(self.extent.height, height));
        let scale = if wanted.is_finite() {
            self.limits.clamp(wanted)
        } else {
            self.limits.single_point()
        };
        let view = Self {
            centre: self.keep_inside(bounds.centre()),
            scale,
            ..*self
        };
        let whole =
            (wanted.is_infinite() || scale.get() <= wanted) && view.centre == bounds.centre();
        Some((view, if whole { Shown::Whole } else { Shown::Partial }))
    }

    /// Where a world place lies on the screen.
    #[must_use]
    pub fn to_screen(&self, at: Point) -> Pixel {
        let s = self.scale.get();
        let half = (
            self.extent.width.get() / 2.0,
            self.extent.height.get() / 2.0,
        );
        Pixel::of(
            Coord::saturating((at.x().get() - self.centre.x().get()) * s + half.0),
            Coord::saturating((at.y().get() - self.centre.y().get()) * s + half.1),
        )
    }

    /// The world place under a pixel of the screen.
    #[must_use]
    pub fn to_world(&self, at: Pixel) -> Point {
        let from_middle = self.offset_from_middle(at);
        let s = self.scale.get();
        Point::of(
            Coord::saturating(self.centre.x().get() + from_middle.0 / s),
            Coord::saturating(self.centre.y().get() + from_middle.1 / s),
        )
    }

    fn offset_from_middle(&self, at: Pixel) -> (f64, f64) {
        (
            at.x().get() - self.extent.width.get() / 2.0,
            at.y().get() - self.extent.height.get() / 2.0,
        )
    }

    fn keep_inside(&self, at: Point) -> Point {
        self.bounds.map_or(at, |bounds| bounds.clamp(at))
    }
}

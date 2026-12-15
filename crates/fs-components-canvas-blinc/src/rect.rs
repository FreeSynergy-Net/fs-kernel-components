//! A place on the screen, in the pixels of the toolkit.
//!
//! Pattern: Value Object – the box of an item or of a world box as the canvas shows it now; worked out once, through the
//! canvas's own projection and view.

use fs_components_canvas::Canvas;
use fs_components_form::view2d::{Bounds, Coord, Pixel, Point};

/// A place on the screen as the toolkit takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    pub x: f32,
    pub y: f32,
}

/// The `f32` of the toolkit for a pixel coordinate.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn px(value: Coord) -> f32 {
    value.get() as f32
}

impl Spot {
    /// Where `pixel` is.
    pub(crate) fn of(pixel: Pixel) -> Self {
        Self {
            x: px(pixel.x()),
            y: px(pixel.y()),
        }
    }

    /// Where the world place `at` lies on `canvas`.
    pub(crate) fn world(canvas: &Canvas, at: Point) -> Self {
        Self::of(canvas.to_screen(at))
    }
}

/// A box on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScreenRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl ScreenRect {
    /// The box of the world box `bounds` on `canvas`.
    pub(crate) fn of(canvas: &Canvas, bounds: &Bounds) -> Self {
        let (a, b) = (
            Spot::world(canvas, bounds.min()),
            Spot::world(canvas, bounds.max()),
        );
        Self {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            w: (b.x - a.x).abs(),
            h: (b.y - a.y).abs(),
        }
    }

    /// The middle.
    pub(crate) fn middle(&self) -> Spot {
        Spot {
            x: self.x + self.w / 2.0,
            y: self.y + self.h / 2.0,
        }
    }

    /// The far corner (where the resize handle sits).
    pub(crate) fn far(&self) -> Spot {
        Spot {
            x: self.x + self.w,
            y: self.y + self.h,
        }
    }

    /// The point where the line from the middle towards `toward` leaves this box.
    pub(crate) fn edge_towards(&self, toward: Spot) -> Spot {
        let middle = self.middle();
        let (dx, dy) = (toward.x - middle.x, toward.y - middle.y);
        let (half_w, half_h) = (self.w / 2.0, self.h / 2.0);
        if dx == 0.0 && dy == 0.0 {
            return middle;
        }
        let along_x = if dx == 0.0 {
            f32::MAX
        } else {
            half_w / dx.abs()
        };
        let along_y = if dy == 0.0 {
            f32::MAX
        } else {
            half_h / dy.abs()
        };
        let along = along_x.min(along_y);
        Spot {
            x: middle.x + dx * along,
            y: middle.y + dy * along,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ScreenRect, Spot};

    fn rect() -> ScreenRect {
        ScreenRect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 50.0,
        }
    }

    #[test]
    fn a_line_to_the_right_leaves_by_the_right_side() {
        let out = rect().edge_towards(Spot { x: 500.0, y: 25.0 });
        assert!(
            (out.x - 100.0).abs() < 1e-3 && (out.y - 25.0).abs() < 1e-3,
            "{out:?}"
        );
    }

    #[test]
    fn a_line_down_leaves_by_the_bottom() {
        let out = rect().edge_towards(Spot { x: 50.0, y: 500.0 });
        assert!(
            (out.x - 50.0).abs() < 1e-3 && (out.y - 50.0).abs() < 1e-3,
            "{out:?}"
        );
    }

    #[test]
    fn a_line_to_the_middle_stays_in_the_middle() {
        let middle = rect().middle();
        assert_eq!(rect().edge_towards(middle), middle);
    }
}

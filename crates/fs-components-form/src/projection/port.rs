//! The port from a canvas's world to the plane of the view.
//!
//! Pattern: Strategy – one trait, one object per kind; a new kind is a new object and nothing existing changes. Logic lives in
//! the object: outside code tells it a place and gets a place back.

use super::ProjectionName;
use crate::view2d::{Pixel, Point, View2d};

/// A kind of projection: the world of the canvas (what its items' positions are measured in) to the plane (what the
/// [`View2d`] pans and zooms), and back. The view's own "world" is this plane; pan, zoom and fit act on the plane.
pub trait Projection: Send + Sync {
    /// The catalog word of this kind.
    fn name(&self) -> &ProjectionName;

    /// The plane place of a world place.
    fn to_plane(&self, world: Point) -> Point;

    /// The world place of a plane place (the inverse of [`Self::to_plane`]).
    fn to_world(&self, plane: Point) -> Point;

    /// Where a world place lies on the screen of `view`.
    fn to_screen(&self, view: &View2d, world: Point) -> Pixel {
        view.to_screen(self.to_plane(world))
    }

    /// The world place under a pixel of the screen of `view`.
    fn world_at(&self, view: &View2d, at: Pixel) -> Point {
        self.to_world(view.to_world(at))
    }
}

//! Finding what lies under a place.
//!
//! Pattern: Facade over the items and edges – the canvas works out the [`Hit`] once and tells the tool; the reach of a handle
//! and of a connector is in pixels (data), turned into world units by the scale of the view.

use fs_components_form::capability::{Edge, Links};
use fs_components_form::view2d::{Point, View2d};

use super::Canvas;
use crate::{Hit, Placement};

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

impl Canvas {
    /// What lies at the world place `at`, as `view` shows it: the handle of a selected item, an item, a connector, nothing.
    pub(super) fn hit(&self, at: Point, view: &View2d) -> Hit {
        let scale = view.scale().get();
        let near_handle = self.limits.handle().get() / scale;
        let near_line = self.limits.connector().get() / scale;
        let selected = self.chosen.items();
        let handle = self
            .items
            .all()
            .into_iter()
            .filter(|(key, _)| selected.contains(key))
            .find(|(_, p)| distance(at, p.far_corner(), p.far_corner()) <= near_handle);
        if let Some((key, _)) = handle {
            return Hit::Handle(key);
        }
        if let Some(item) = self.items.at(at) {
            return Hit::Item(item);
        }
        self.edges()
            .all()
            .into_iter()
            .find(|edge| self.near(edge, at, near_line))
            .map_or(Hit::Nothing, Hit::Connector)
    }

    /// Whether `at` is within `reach` of the line of `edge`.
    fn near(&self, edge: &Edge, at: Point, reach: f64) -> bool {
        let middle = |item| self.items.placement(item).as_ref().map(Placement::middle);
        match (middle(&edge.from), middle(&edge.to)) {
            (Some(a), Some(b)) => distance(at, a, b) <= reach,
            _ => false,
        }
    }
}

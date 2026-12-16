//! Finding what lies under a place.
//!
//! Pattern: Facade over the items and edges – the canvas works out the [`Hit`] once and tells the tool; the reach of a handle
//! and of a connector is in pixels (data), turned into world units by the scale of the view.

use fs_components_form::capability::{Links, Viewport};
use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Point, Span, View2d};

use super::Canvas;
use crate::{Band, Hit};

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
    /// What lies at the world place `at` now (the same finding the pointer uses).
    #[must_use]
    pub fn found_at(&self, at: Point) -> Hit {
        self.hit(at, &self.view())
    }

    /// How far (world units) a curve may be from its pieces at the scale of `view`.
    pub(super) fn flatness(&self, view: &View2d) -> Span {
        let world = self.styles.tolerance().get() / view.scale().get();
        Span::new(world).unwrap_or_else(|_| self.styles.tolerance())
    }

    /// What lies at the world place `at`, as `view` shows it: walked from the front band to the back one, so what is drawn on
    /// top is found first: the handle of a selected item, an item of a band, a connector, nothing.
    pub(super) fn hit(&self, at: Point, view: &View2d) -> Hit {
        let scale = view.scale().get();
        let near_line = self.limits.connector().get() / scale;
        let selected = self.chosen.items();
        for band in self.stack.bands().iter().rev() {
            let found = match band {
                Band::Chosen => self
                    .handle_at(at, &selected, self.limits.handle().get() / scale)
                    .map(Hit::Handle)
                    .or_else(|| self.item_in(at, Band::Chosen, &selected)),
                Band::Items | Band::Notes => self.item_in(at, *band, &selected),
                Band::Edges => self.connector_at(at, near_line),
                Band::Backdrop | Band::Overlay => None,
            };
            if let Some(hit) = found {
                return hit;
            }
        }
        Hit::Nothing
    }

    fn item_in(&self, at: Point, band: Band, selected: &[ItemKey]) -> Option<Hit> {
        self.items
            .at_in(at, band, &self.stack, selected)
            .map(Hit::Item)
    }

    fn handle_at(&self, at: Point, selected: &[ItemKey], reach: f64) -> Option<ItemKey> {
        self.items
            .all()
            .into_iter()
            .filter(|(key, _)| selected.contains(key))
            .find(|(_, p)| distance(at, p.far_corner(), p.far_corner()) <= reach)
            .map(|(key, _)| key)
    }

    fn connector_at(&self, at: Point, reach: f64) -> Option<Hit> {
        let reach = Span::new(reach).ok()?;
        self.edges()
            .all()
            .into_iter()
            .find(|edge| {
                self.course_of(edge)
                    .is_some_and(|course| course.passes_within(at, reach))
            })
            .map(Hit::Connector)
    }
}

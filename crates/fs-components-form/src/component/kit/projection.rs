//! The projection rows: the way back is the way there, and the screen agrees with the view.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use super::KitFault;
use crate::projection::Projection;
use crate::view2d::{Extent, Limits, Point, View2d};

const EPS: f64 = 1e-6;

fn near(a: Point, b: Point) -> bool {
    let close = |x: f64, y: f64| (x - y).abs() <= EPS * (1.0 + x.abs().max(y.abs()));
    close(a.x().get(), b.x().get()) && close(a.y().get(), b.y().get())
}

fn samples() -> Vec<Point> {
    [(0.0, 0.0), (12.5, -7.25), (-300.0, 410.0), (1.0e4, 2.0e4)]
        .iter()
        .map(|(x, y)| Point::new(*x, *y).expect("finite literal"))
        .collect()
}

fn view() -> View2d {
    View2d::new(
        Extent::new(800.0, 600.0).expect("positive literal"),
        Limits::standard(),
    )
}

/// Run every row on `element`.
#[must_use]
pub fn check_projection(element: &dyn Projection) -> Vec<KitFault> {
    let rows: [(&'static str, bool); 2] = [
        ("round-trip", round_trip(element)),
        ("screen-agrees-with-the-view", screen_agrees(element)),
    ];
    rows.iter()
        .filter(|(_, held)| !held)
        .map(|(row, _)| KitFault::ProjectionRow(row))
        .collect()
}

/// World to plane and back is the same place.
fn round_trip(element: &dyn Projection) -> bool {
    samples()
        .iter()
        .all(|at| near(element.to_world(element.to_plane(*at)), *at))
}

/// The screen place of a world place is the view's screen place of its plane place, and the pixel leads back to the place.
fn screen_agrees(element: &dyn Projection) -> bool {
    let view = view();
    samples().iter().all(|at| {
        let pixel = element.to_screen(&view, *at);
        pixel == view.to_screen(element.to_plane(*at)) && near(element.world_at(&view, pixel), *at)
    })
}

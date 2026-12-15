//! The backdrop rows: the plan is the same every time, and nothing in it lies outside the view.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element and the projection to plan with.

use super::KitFault;
use crate::backdrop::{Backdrop, Drawn};
use crate::projection::Projection;
use crate::view2d::{Extent, Limits, Pixel, Steps, View2d};

const EPS: f64 = 1e-6;

fn views() -> Vec<View2d> {
    let near = View2d::new(
        Extent::new(800.0, 600.0).expect("positive literal"),
        Limits::standard(),
    );
    vec![
        near,
        near.zoomed(Steps::new(-100_000)),
        near.zoomed(Steps::new(100_000)),
    ]
}

/// Run every row on `element`, planned through `projection`.
#[must_use]
pub fn check_backdrop(element: &dyn Backdrop, projection: &dyn Projection) -> Vec<KitFault> {
    let rows: [(&'static str, bool); 2] = [
        (
            "same-plan-every-time",
            views()
                .iter()
                .all(|v| element.plan(v, projection) == element.plan(v, projection)),
        ),
        (
            "inside-the-view",
            views()
                .iter()
                .all(|v| inside(v, &element.plan(v, projection))),
        ),
    ];
    rows.iter()
        .filter(|(_, held)| !held)
        .map(|(row, _)| KitFault::BackdropRow(row))
        .collect()
}

/// Every line's ends lie on the screen of the view. (A picture may reach beyond it: it is clipped by the host.)
fn inside(view: &View2d, drawn: &Drawn) -> bool {
    let (width, height) = (view.extent().width().get(), view.extent().height().get());
    let on = |at: Pixel| {
        let (x, y) = (at.x().get(), at.y().get());
        x >= -EPS && y >= -EPS && x <= width + EPS && y <= height + EPS
    };
    match drawn {
        Drawn::Lines(lines) => lines.iter().all(|l| on(l.from) && on(l.to)),
        Drawn::Nothing | Drawn::Picture(_) => true,
    }
}

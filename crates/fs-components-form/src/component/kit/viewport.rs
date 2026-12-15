//! The viewport rows: pan then reverse, zoom clamps, fit contains all (or says partial), zoom-at keeps its point.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element (fresh, unbounded, because the rows
//! change it).

use fs_kernel_decision::Ruling;

use super::KitFault;
use crate::capability::{Told, Viewport};
use crate::view2d::{Offset, Pixel, Point, Steps};

/// A row: `Err` names it.
type Row = fn(&dyn Viewport) -> Result<(), &'static str>;

const EPS: f64 = 1e-6;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS * (1.0 + a.abs().max(b.abs()))
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).expect("finite literal")
}

fn failed(row: &'static str) -> Vec<KitFault> {
    vec![KitFault::ViewportRow(row)]
}

/// Run every row on `element`.
#[must_use]
pub fn check_viewport(element: &dyn Viewport) -> Vec<KitFault> {
    let rows: [Row; 5] = [
        pan_then_reverse,
        zoom_clamps,
        fit_contains_all,
        zoom_at_keeps_the_point,
        fit_of_nothing,
    ];
    rows.iter()
        .filter_map(|row| row(element).err())
        .flat_map(failed)
        .collect()
}

fn answered(told: &Told) -> bool {
    matches!(told, Ruling::Yes(_))
}

/// Pan, then pan the reverse: the centre is the original.
fn pan_then_reverse(element: &dyn Viewport) -> Result<(), &'static str> {
    const ROW: &str = "pan-then-reverse";
    let before = element.view().centre();
    let by = Offset::new(12.5, -7.25).expect("finite literal");
    if !answered(&element.pan(by)) || element.view().centre() == before {
        return Err(ROW);
    }
    if !answered(&element.pan(by.reversed())) {
        return Err(ROW);
    }
    let back = element.view().centre();
    if near(back.x().get(), before.x().get()) && near(back.y().get(), before.y().get()) {
        Ok(())
    } else {
        Err(ROW)
    }
}

/// Zooming far in and far out stops at the limits of the data.
fn zoom_clamps(element: &dyn Viewport) -> Result<(), &'static str> {
    const ROW: &str = "zoom-clamps";
    let limits = element.view().limits();
    let _told = element.zoom_by(Steps::new(100_000));
    if element.view().scale() != limits.max() {
        return Err(ROW);
    }
    let _told = element.zoom_by(Steps::new(-100_000));
    if element.view().scale() != limits.min() {
        return Err(ROW);
    }
    Ok(())
}

/// After a fit every point lies inside the view, or the answer said it is partial (`NotYet`).
fn fit_contains_all(element: &dyn Viewport) -> Result<(), &'static str> {
    const ROW: &str = "fit-contains-all";
    let points = [point(-40.0, 10.0), point(55.0, -20.0), point(5.0, 30.0)];
    let told = element.fit(&points);
    if matches!(told, Ruling::NotYet(_)) {
        return Ok(());
    }
    if !answered(&told) {
        return Err(ROW);
    }
    let view = element.view();
    let (width, height) = (view.extent().width().get(), view.extent().height().get());
    let inside = points.iter().all(|at| {
        let pixel = view.to_screen(*at);
        let (x, y) = (pixel.x().get(), pixel.y().get());
        x >= -EPS && y >= -EPS && x <= width + EPS && y <= height + EPS
    });
    if inside { Ok(()) } else { Err(ROW) }
}

/// Zooming around a pixel keeps the world place under that pixel.
fn zoom_at_keeps_the_point(element: &dyn Viewport) -> Result<(), &'static str> {
    const ROW: &str = "zoom-at-keeps-the-point";
    let at = Pixel::new(37.0, 91.0).expect("finite literal");
    let before = element.view();
    let up = before.zoomed(Steps::new(1)).scale() != before.scale();
    let kept = before.to_world(at);
    if !answered(&element.zoom_at(Steps::new(if up { 1 } else { -1 }), at)) {
        return Err(ROW);
    }
    let after = element.view();
    let now = after.to_world(at);
    if after.scale() != before.scale()
        && near(kept.x().get(), now.x().get())
        && near(kept.y().get(), now.y().get())
    {
        Ok(())
    } else {
        Err(ROW)
    }
}

/// A fit with no point is not done and not guessed: `NotYet`, the view stays.
fn fit_of_nothing(element: &dyn Viewport) -> Result<(), &'static str> {
    let before = element.view();
    if matches!(element.fit(&[]), Ruling::NotYet(_)) && element.view() == before {
        Ok(())
    } else {
        Err("fit-of-nothing")
    }
}

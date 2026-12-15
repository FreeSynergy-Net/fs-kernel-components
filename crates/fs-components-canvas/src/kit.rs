//! The kit rows every `Viewport` holder passes.
//!
//! Pattern: Template Method – the kit fixes the steps, the holder gives the object. Run [`check_viewport`] in the holder's
//! test with a fresh, unbounded holder; the rows change it.

use std::fmt;

use crate::{Offset, Pixel, Point, Refusal, Steps, Viewport};

/// A row that failed: which one and what was seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitFault {
    row: &'static str,
    seen: String,
}

impl fmt::Display for KitFault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "viewport row `{}` failed: {}", self.row, self.seen)
    }
}

impl std::error::Error for KitFault {}

const EPS: f64 = 1e-6;

fn fault(row: &'static str, seen: impl fmt::Display) -> KitFault {
    KitFault {
        row,
        seen: seen.to_string(),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS * (1.0 + a.abs().max(b.abs()))
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).expect("finite literal")
}

/// Run every row on `holder` (fresh, unbounded).
///
/// # Errors
/// The first row that fails.
pub fn check_viewport(holder: &dyn Viewport) -> Result<(), KitFault> {
    pan_then_reverse(holder)?;
    zoom_clamps(holder)?;
    fit_contains_all(holder)?;
    zoom_at_keeps_the_point(holder)?;
    fit_refuses_nothing(holder)
}

/// Pan, then pan the reverse: the centre is the original.
fn pan_then_reverse(holder: &dyn Viewport) -> Result<(), KitFault> {
    const ROW: &str = "pan-then-reverse";
    let before = holder.view().centre();
    let by = Offset::new(12.5, -7.25).expect("finite literal");
    let moved = holder.pan(by).map_err(|e| fault(ROW, e))?;
    if moved.centre() == before {
        return Err(fault(ROW, "the pan changed nothing"));
    }
    let back = holder.pan(by.reversed()).map_err(|e| fault(ROW, e))?;
    let (a, b) = (back.centre(), before);
    if near(a.x().get(), b.x().get()) && near(a.y().get(), b.y().get()) {
        Ok(())
    } else {
        Err(fault(ROW, "the centre did not come back"))
    }
}

/// Zooming far in and far out stops at the limits of the data.
fn zoom_clamps(holder: &dyn Viewport) -> Result<(), KitFault> {
    const ROW: &str = "zoom-clamps";
    let limits = holder.view().limits();
    let most = holder
        .zoom(Steps::new(100_000))
        .map_err(|e| fault(ROW, e))?;
    if most.scale() != limits.max() {
        return Err(fault(ROW, "zoom in did not stop at the largest scale"));
    }
    let least = holder
        .zoom(Steps::new(-100_000))
        .map_err(|e| fault(ROW, e))?;
    if least.scale() != limits.min() {
        return Err(fault(ROW, "zoom out did not stop at the smallest scale"));
    }
    Ok(())
}

/// After a fit every point lies inside the view.
fn fit_contains_all(holder: &dyn Viewport) -> Result<(), KitFault> {
    const ROW: &str = "fit-contains-all";
    let points = [point(-40.0, 10.0), point(55.0, -20.0), point(5.0, 30.0)];
    let view = holder.fit(&points).map_err(|e| fault(ROW, e))?;
    let (width, height) = (view.extent().width().get(), view.extent().height().get());
    for at in points {
        let (x, y) = {
            let pixel = view.to_screen(at);
            (pixel.x().get(), pixel.y().get())
        };
        if x < -EPS || y < -EPS || x > width + EPS || y > height + EPS {
            return Err(fault(
                ROW,
                format!("a point lies outside at {x:.2}, {y:.2}"),
            ));
        }
    }
    Ok(())
}

/// Zooming around a pixel keeps the world place under that pixel.
fn zoom_at_keeps_the_point(holder: &dyn Viewport) -> Result<(), KitFault> {
    const ROW: &str = "zoom-at-keeps-the-point";
    let at = Pixel::new(37.0, 91.0).expect("finite literal");
    let steps = {
        let view = holder.view();
        let up = view.zoomed(Steps::new(1)).scale() != view.scale();
        Steps::new(if up { 1 } else { -1 })
    };
    let before = holder.view();
    let kept = before.to_world(at);
    let after = holder.zoom_at(steps, at).map_err(|e| fault(ROW, e))?;
    if after.scale() == before.scale() {
        return Err(fault(ROW, "the scale did not change"));
    }
    let now = after.to_world(at);
    if near(kept.x().get(), now.x().get()) && near(kept.y().get(), now.y().get()) {
        Ok(())
    } else {
        Err(fault(ROW, "the place under the pixel moved"))
    }
}

/// A fit with no point is refused, not guessed.
fn fit_refuses_nothing(holder: &dyn Viewport) -> Result<(), KitFault> {
    match holder.fit(&[]) {
        Err(Refusal::NothingToFit) => Ok(()),
        other => Err(fault("fit-refuses-nothing", format!("answered {other:?}"))),
    }
}

//! Where a connector leaves and meets its items.
//!
//! Pattern: Template Method helper – the ONE place that works out the two end points of a connector from the two boxes and the
//! anchors: an `Auto` end is where the line toward the other end leaves the border; a `Fixed` end is its point. Never NaN,
//! never a panic: a vertical or horizontal line, equal middles and overlapping boxes all have an answer.

use fs_components_form::view2d::{Bounds, Point};

use crate::anchor::world;
use crate::{Anchor, Ends};

/// A place as two plain numbers (inside this module only).
pub(super) type Xy = (f64, f64);

pub(super) fn xy(p: Point) -> Xy {
    (p.x().get(), p.y().get())
}

/// One end: its place on the border and the way out of the item there.
pub(super) struct End {
    pub at: Xy,
    pub out: Xy,
}

/// Both ends.
pub(super) struct Reach {
    pub start: End,
    pub end: End,
}

/// The distance from the middle at which the ray along `(ux, uy)` leaves a box of half sides `(hw, hh)`.
fn exit(hw: f64, hh: f64, ux: f64, uy: f64) -> f64 {
    let along_x = if ux.abs() < f64::EPSILON {
        f64::INFINITY
    } else {
        hw / ux.abs()
    };
    let along_y = if uy.abs() < f64::EPSILON {
        f64::INFINITY
    } else {
        hh / uy.abs()
    };
    let t = along_x.min(along_y);
    if t.is_finite() { t } else { 0.0 }
}

/// The side a border point lies on, as the outward direction.
fn outward(at: Xy, bounds: &Bounds) -> Xy {
    let (cx, cy) = xy(bounds.centre());
    let (hw, hh) = (bounds.width().get() / 2.0, bounds.height().get() / 2.0);
    let nx = if hw > 0.0 { (at.0 - cx) / hw } else { 0.0 };
    let ny = if hh > 0.0 { (at.1 - cy) / hh } else { 0.0 };
    if nx.abs() >= ny.abs() && nx != 0.0 {
        (nx.signum(), 0.0)
    } else if ny != 0.0 {
        (0.0, ny.signum())
    } else {
        (1.0, 0.0)
    }
}

/// The two end points of the connector from the box `from` to the box `to`.
pub(super) fn reach(from: &Bounds, to: &Bounds, ends: Ends) -> Reach {
    let (c1, c2) = (xy(from.centre()), xy(to.centre()));
    let fixed = |anchor: Anchor, bounds: &Bounds| match anchor {
        Anchor::Fixed(point) => Some(xy(point.at(bounds))),
        Anchor::Auto => None,
    };
    let (f1, f2) = (fixed(ends.from, from), fixed(ends.to, to));
    // An auto end looks at the other end: its fixed point, else its middle.
    let (look1, look2) = (f2.unwrap_or(c2), f1.unwrap_or(c1));
    let auto = |bounds: &Bounds, middle: Xy, look: Xy, partner: Option<Xy>| {
        let (dx, dy) = (look.0 - middle.0, look.1 - middle.1);
        let dist = dx.hypot(dy);
        if dist < f64::EPSILON {
            return middle;
        }
        let (ux, uy) = (dx / dist, dy / dist);
        let t = exit(
            bounds.width().get() / 2.0,
            bounds.height().get() / 2.0,
            ux,
            uy,
        );
        // Boxes that overlap: never run past the other end, take the shorter way.
        let limit = if partner.is_some() { dist } else { dist / 2.0 };
        let t = t.min(limit);
        (ux.mul_add(t, middle.0), uy.mul_add(t, middle.1))
    };
    let a1 = f1.unwrap_or_else(|| auto(from, c1, look1, f2));
    let a2 = f2.unwrap_or_else(|| auto(to, c2, look2, f1));
    Reach {
        start: End {
            at: a1,
            out: outward(a1, from),
        },
        end: End {
            at: a2,
            out: outward(a2, to),
        },
    }
}

/// A [`Point`] from two numbers of this module.
pub(super) fn point(at: Xy) -> Point {
    world(at.0, at.1)
}

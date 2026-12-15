//! The gesture the select tool is in.
//!
//! Pattern: State – what a press has turned into so far; a closed set of five.

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Coord, Offset, Pixel, Point, Span};

/// Pattern: State – a press of the select tool.
pub(super) enum Gesture {
    /// No press.
    Idle,
    /// Dragging these items.
    Moving {
        items: Vec<ItemKey>,
        from: Point,
        to: Point,
        start: Pixel,
        now: Pixel,
    },
    /// Dragging the far corner of an item.
    Resizing {
        item: ItemKey,
        from: Point,
        to: Point,
        start: Pixel,
        now: Pixel,
    },
    /// A press on empty space: a click, or a rubber band.
    Banding {
        from: Point,
        to: Point,
        start: Pixel,
        now: Pixel,
    },
    /// Panning, with the world place that stays under the pointer.
    Panning { anchor: Point },
}

/// The step from `from` to `to`.
pub(super) fn step(from: Point, to: Point) -> Offset {
    Offset::of(
        Coord::saturating(to.x().get() - from.x().get()),
        Coord::saturating(to.y().get() - from.y().get()),
    )
}

/// Whether two screen places are `limit` or more apart.
pub(super) fn apart(a: Pixel, b: Pixel, limit: Span) -> bool {
    (a.x().get() - b.x().get()).hypot(a.y().get() - b.y().get()) >= limit.get()
}

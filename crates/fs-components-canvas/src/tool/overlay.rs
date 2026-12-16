//! What the host draws for a tool at work.
//!
//! Pattern: Value Object – a closed set of the things a tool shows while a gesture runs; the host draws them with its theme.

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Bounds, Offset, Point};

use crate::{Anchor, Frame};

/// Pattern: Value Object – the overlay of the active tool.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Overlay {
    /// Nothing.
    None,
    /// A rubber band.
    Band(Bounds),
    /// The items being dragged, shifted by this much so far.
    Dragging(Offset),
    /// The item being resized, its far corner shifted by this much so far.
    Resizing(Offset),
    /// A shape being framed (rule `box`: a box, rule `segment`: a line from start to end).
    Frame(Frame),
    /// A connector being drawn from an item to the pointer.
    Line {
        /// Where it starts.
        from: ItemKey,
        /// Where the pointer is.
        to: Point,
    },
    /// A connector being drawn with the anchors it would get: from an item (at `from_anchor`) to the pointer, or, over an
    /// item, to the snap point of its anchor (the preview).
    Link {
        /// Where it starts.
        from: ItemKey,
        /// How it is held at the start.
        from_anchor: Anchor,
        /// Where the pointer is.
        to: Point,
        /// The item the pointer is over (not the start item) and the anchor a drop there would give.
        over: Option<(ItemKey, Anchor)>,
    },
}

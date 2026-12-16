//! What the host draws for a tool at work.
//!
//! Pattern: Value Object – a closed set of the things a tool shows while a gesture runs; the host draws them with its theme.

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Bounds, Offset, Point};

use crate::Frame;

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
}

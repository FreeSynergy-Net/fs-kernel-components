//! A pointer event, as a tool gets it.
//!
//! Pattern: Value Object – the place in WORLD coordinates (through the view and the projection already), the place on the
//! screen (for the drag threshold, which is in pixels), and what lies under it, found by the canvas.

use fs_components_form::view2d::{Pixel, Point};

use crate::Hit;

/// Pattern: Value Object – which moment of a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The button went down.
    Down,
    /// The pointer moved with the button down.
    Drag,
    /// The button came up.
    Up,
}

/// Pattern: Value Object – which button: the main one or the middle one (pan).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// The main button.
    Primary,
    /// The middle button.
    Middle,
}

/// Pattern: Value Object – one pointer event.
#[derive(Clone, Debug, PartialEq)]
pub struct Pointer {
    /// The moment.
    pub phase: Phase,
    /// The button.
    pub button: Button,
    /// Where, in world coordinates.
    pub at: Point,
    /// Where, on the screen.
    pub pixel: Pixel,
    /// What lies there.
    pub under: Hit,
}

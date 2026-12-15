//! An arrow key.
//!
//! Pattern: Value Object – a closed set of four; the step of each is worked out here, once.

use fs_components_form::view2d::{Coord, Offset, Span};

/// Pattern: Value Object – a direction on the screen (y grows downwards).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Up.
    Up,
    /// Down.
    Down,
}

impl Direction {
    /// One `step` this way.
    #[must_use]
    pub fn by(self, step: Span) -> Offset {
        let s = step.get();
        let (dx, dy) = match self {
            Self::Left => (-s, 0.0),
            Self::Right => (s, 0.0),
            Self::Up => (0.0, -s),
            Self::Down => (0.0, s),
        };
        Offset::of(Coord::saturating(dx), Coord::saturating(dy))
    }
}

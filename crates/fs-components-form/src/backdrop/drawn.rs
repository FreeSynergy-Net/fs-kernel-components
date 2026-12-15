//! What a backdrop asks the host to draw.
//!
//! Pattern: Value Object – a closed answer (nothing, lines, a picture), in pixels of the view; colours and the picture itself
//! are the host's.

use super::PictureName;
use crate::view2d::Pixel;

/// A straight line on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// One end.
    pub from: Pixel,
    /// The other end.
    pub to: Pixel,
}

/// A picture and the corners where it goes on the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Which picture.
    pub picture: PictureName,
    /// Top left corner.
    pub from: Pixel,
    /// Bottom right corner.
    pub to: Pixel,
}

/// The plan of one backdrop for one view.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Drawn {
    /// Nothing behind the items.
    Nothing,
    /// Lines (a grid).
    Lines(Vec<Line>),
    /// One picture.
    Picture(Placed),
}

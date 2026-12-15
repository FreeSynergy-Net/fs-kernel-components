//! The value objects and the state of a 2D view (H-3): centre, scale, bounds, fit, zoom steps from data.
//!
//! Pattern: Facade over Value Objects and a State – the capability `Viewport` (module `capability`) holds a [`View2d`];
//! the logic of pan, zoom and fit is written here once. Pure numbers, no toolkit.

mod coord;
mod geometry;
mod limits;
mod problem;
pub mod table;
mod view;

pub use coord::{Coord, Scale, Span, Steps};
pub use geometry::{Bounds, Offset, Pixel, Point};
pub use limits::Limits;
pub use problem::ViewProblem;
pub(crate) use table::{bad, number, parse, word};
pub use view::{Extent, Shown, View2d};

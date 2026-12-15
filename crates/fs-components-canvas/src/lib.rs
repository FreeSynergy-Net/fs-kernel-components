//! The canvas component, slice 1 (H-3): the state of a 2D view and the capability that tells it.
//!
//! Pattern: State + Mixin – [`View2d`] is the state object (centre, scale, bounds, fit, zoom steps from data); the trait
//! [`Viewport`] is the capability every holder (`PictureView`, `Canvas`, later `Map`) implements; [`kit`] holds the rows each holder
//! must pass. Pure state: no toolkit, no drawing. The pan and zoom of `fs-components-map` moves in here in a later slice.

mod coord;
pub mod fake;
mod geometry;
pub mod kit;
mod limits;
mod refusal;
mod view;
mod viewport;

pub use coord::{Coord, Scale, Span, Steps};
pub use fake::FakeHolder;
pub use geometry::{Bounds, Offset, Pixel, Point};
pub use limits::Limits;
pub use refusal::Refusal;
pub use view::{Extent, View2d};
pub use viewport::{NoViewport, ViewHolder, ViewOrder, Viewed, Viewport};

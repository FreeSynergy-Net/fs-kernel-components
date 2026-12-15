//! How a canvas's own coordinates become the plane a [`crate::view2d::View2d`] looks at (H-3, slice 2).
//!
//! Pattern: Strategy – the trait [`Projection`] with the kind [`Plane`] (linear; whiteboards). The map's Web-Mercator moves
//! behind the same trait in a later slice (`fs-components-map` keeps its own maths until then). Pure numbers, no toolkit.

mod name;
mod plane;
mod port;

pub use name::ProjectionName;
pub use plane::Plane;
pub use port::Projection;

//! How a connector runs from one item to the other.
//!
//! Pattern: Strategy – one trait, `EdgeRoute`, and one object per style (`Straight`, `Bezier`); a new style is a new object,
//! registered by its name word in `EdgeStyles`, and no existing file changes. Facade – this file declares the parts.

mod bezier;
mod ends;
mod straight;
mod styles;

use fs_components_form::view2d::{Bounds, Span};

pub use bezier::Bezier;
pub use straight::Straight;
pub use styles::EdgeStyles;

use crate::{Course, EdgeStyle, Ends};

/// Pattern: Strategy – the way a connector takes.
pub trait EdgeRoute: Send + Sync {
    /// The name word of this style.
    fn style(&self) -> EdgeStyle;

    /// The course from the box `from` to the box `to` with the anchors `ends`; curves are cut into pieces no further than
    /// `flatness` (world units) from the true curve.
    fn course(&self, from: &Bounds, to: &Bounds, ends: Ends, flatness: Span) -> Course;
}

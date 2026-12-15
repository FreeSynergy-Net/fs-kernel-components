//! The port of a background layer.
//!
//! Pattern: Strategy – one trait, one object per kind. Tell it the view and the projection, get the plan back.

use super::{BackdropName, Drawn};
use crate::projection::Projection;
use crate::view2d::View2d;

/// A kind of background layer.
pub trait Backdrop: Send + Sync {
    /// The catalog word of this kind.
    fn name(&self) -> &BackdropName;

    /// What lies behind the items when the canvas shows `view` through `projection`. The same view and projection always
    /// give the same plan, and nothing in it lies outside the view.
    fn plan(&self, view: &View2d, projection: &dyn Projection) -> Drawn;
}

//! The grains of the 2D family.
//!
//! Pattern: Composite – leaf (`Primitive`), component with its own model (`Widget`), container (`Frame`), working area
//! (`Workbench`, a kind of `Frame`).

use std::sync::Arc;

use fs_components_catalog::PlaceSpec;
use fs_components_form::component::{ComponentRole, ModeName, PlaceName, ShownValue};

use super::{FlatComponent, FlatCtx, MountedFlat};

/// Pattern: Composite (leaf) – draws ONE value; its kind and roles are [`serves`](fs_components_form::component::Component::serves).
pub trait Primitive: FlatComponent {}

/// Pattern: Composite (component with its own model) – a collection or one whole record; single values inside are drawn by
/// the primitives of [`FlatCtx::components`].
pub trait Widget: FlatComponent {
    /// Its own model (a board: cards, grouping, lanes).
    type Model: Send + 'static;

    /// The roles it asks primitives for, so the catalog can prove there are no gaps before the first drawing.
    fn part_roles(&self) -> &[ComponentRole];

    /// Mount over its own model.
    fn mount_model(&self, model: Self::Model, ctx: FlatCtx) -> Box<dyn MountedModel<Self::Model>>;
}

/// Pattern: Composite (instance) – a widget's handle can be told its own model again.
pub trait MountedModel<M>: MountedFlat {
    /// The model after a change.
    fn refresh_model(&self, model: M);
}

/// Pattern: Value Object – one child in one place of a container: any flat component, with the value it shows.
#[derive(Clone)]
pub struct Placed {
    /// The place.
    pub place: PlaceName,
    /// The child; the container never looks at what it is.
    pub child: Arc<dyn FlatComponent>,
    /// Its value.
    pub value: ShownValue,
}

/// Pattern: Composite (container) – places filled with any flat components; no data of its own. States pass down through
/// `HasState::inherit`.
pub trait Frame: FlatComponent {
    /// The places of its block (read from the catalog, not written twice).
    fn places(&self) -> &[PlaceSpec];

    /// Mount with these children.
    fn mount_places(&self, children: Vec<Placed>, ctx: FlatCtx) -> Box<dyn MountedFlat>;
}

/// Pattern: Composite (container) extended – a whole working area (ADR 0037). Its look per use is a profile the host hands
/// in with the context; it never picks its own.
pub trait Workbench: Frame {
    /// The modes it serves.
    fn modes(&self) -> &[ModeName];
}

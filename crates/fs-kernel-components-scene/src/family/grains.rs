//! The grains of the 3D family.
//!
//! Pattern: Composite – leaf (`Thing`, a kind of it `Figure`), container (`Group`, a kind of it `Space`).

use std::sync::Arc;

use fs_components_form::component::ShownValue;

use super::{MountedScene, Placement, SceneComponent, SceneCtx};

/// Pattern: Composite (leaf) – ONE thing: a node with a mesh. The neutral `scene.marker` is its Null Object.
pub trait Thing: SceneComponent {}

/// Pattern: Composite (leaf) – a thing that stands for a person or a profile, with a label anchor.
pub trait Figure: Thing {}

/// Pattern: Value Object – one child of a group: any scene component, its value and its place.
#[derive(Clone)]
pub struct SceneChild {
    /// The child; the group never looks at what it is.
    pub child: Arc<dyn SceneComponent>,
    /// Its value.
    pub value: ShownValue,
    /// Its place in the group.
    pub place: Placement,
}

/// Pattern: Composite (container) – a node with children; places them. States pass down through `HasState::inherit`.
pub trait Group: SceneComponent {
    /// Mount with these children.
    fn mount_group(&self, children: Vec<SceneChild>, ctx: SceneCtx) -> Box<dyn MountedScene>;
}

/// Pattern: Composite (container) – a whole space (glTF `scene`): camera and lights are its fields, not components.
pub trait Space: Group {}

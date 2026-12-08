//! A scene component and its mounted handle.
//!
//! Pattern: Composite (root of the 3D family) – told a value, it answers with scene nodes.

use std::sync::Arc;

use fs_components_form::component::{ChooseComponent, Component, ShownValue};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::state::HasState;
use fs_interfaces::object::Command;
use fs_kernel_scene_stage::{OnSignal, SceneChange, Signal};

use super::Placement;

/// Pattern: Parameter Object with Dependency Injection – what a scene component gets besides its value.
#[derive(Clone)]
pub struct SceneCtx {
    /// Words, language and clock (labels are drawn by the host).
    pub draw: DrawCtx,
    /// Who draws the values inside (the catalog).
    pub components: Arc<dyn ChooseComponent<dyn SceneComponent>>,
    /// Where it stands.
    pub place: Placement,
    /// Which signal becomes which command (data of the description).
    pub on_signal: Arc<[OnSignal]>,
}

/// Pattern: Composite (root of the 3D family) – told a value, it makes the handle that puts nodes on the stage.
pub trait SceneComponent: Component {
    /// Mount over `value`.
    fn mount_scene(&self, value: ShownValue, ctx: SceneCtx) -> Box<dyn MountedScene>;
}

/// Pattern: Composite (instance) – the handle of the 3D family; every one has states (`hidden` = not put, `disabled` = a
/// pick gives no command).
pub trait MountedScene: HasState {
    /// What to put on or take from the stage.
    fn nodes(&self) -> Vec<SceneChange>;

    /// A signal of the stage becomes a command of the served value.
    fn signal(&self, signal: &Signal) -> Option<Command>;
}

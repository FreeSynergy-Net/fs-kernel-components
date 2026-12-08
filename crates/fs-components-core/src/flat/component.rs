//! A flat component and its mounted handle.
//!
//! Pattern: Composite (root of the 2D family) – anything that draws elements; containers hold it only as this.

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_form::capability::Told;
use fs_components_form::component::{ChooseComponent, Component, Room, ShownValue};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::key::KeyEvent;
use fs_components_form::state::HasState;

/// Pattern: Parameter Object with Dependency Injection – what a flat component gets besides its value.
#[derive(Clone)]
pub struct FlatCtx {
    /// What every component of today gets.
    pub draw: DrawCtx,
    /// Who draws the values inside (the catalog).
    pub components: Arc<dyn ChooseComponent<dyn FlatComponent>>,
}

/// Pattern: Composite (root of the 2D family) – told a value, it makes the handle that draws it.
pub trait FlatComponent: Component {
    /// Mount over `value`.
    fn mount_flat(&self, value: ShownValue, ctx: FlatCtx) -> Box<dyn MountedFlat>;
}

/// Pattern: Composite (instance) – the handle of the 2D family; every one has states.
pub trait MountedFlat: HasState {
    /// The elements for this room.
    fn build(&self, room: Room) -> Div;

    /// A key; `Nothing` = not handled.
    fn key(&self, _key: KeyEvent) -> Told {
        Told::Nothing
    }
}

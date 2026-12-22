//! The block `tile-grid` of the catalog on the list (the tiles kind: Q5, no second block).
//!
//! Pattern: Factory (catalog entry) + Decorator – the entry is the list entry made of the block `tile-grid`; the mount is the list's
//! mount with the 2D focus added. The rows come through [`ListBinding::of`](crate::list::ListBinding::of) of the same block.

use fs_components_catalog::BlockSpec;
use fs_components_core::flat::{FlatComponent, FlatCtx, MountedModel, Widget};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_components_form::focus_shape::{FocusShape, Wrap};
use fs_kernel_types::KindKey;
use fs_kernel_types::TypeProblem;

use super::mounted::MountedTilesView;
use super::{MountedTiles, Tiles};
use crate::list::{List, ListComponent, ListModel, MountedList};

/// Pattern: Factory (catalog entry) – the tiles component: the list entry under the name of the block `tile-grid` (that block IS the tiles kind).
#[derive(Clone)]
pub struct TilesComponent {
    list: ListComponent,
}

impl TilesComponent {
    /// The entry of `block` (the block `tile-grid` of the contract).
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block name or a command slot breaks the word rule (a contract word cannot).
    pub fn of(block: &BlockSpec) -> Result<Self, TypeProblem> {
        Ok(Self {
            list: ListComponent::of(block)?,
        })
    }

    /// The capabilities its block declares (`has`).
    #[must_use]
    pub fn declares(&self) -> &[KindKey] {
        self.list.declares()
    }
}

impl Component for TilesComponent {
    fn name(&self) -> &ComponentName {
        self.list.name()
    }

    fn families(&self) -> &[Family] {
        self.list.families()
    }

    fn serves(&self) -> &[Serves] {
        self.list.serves()
    }

    fn commands(&self) -> &[CommandSlot] {
        self.list.commands()
    }
}

impl FlatComponent for TilesComponent {}

impl Widget for TilesComponent {
    type Model = ListModel;

    fn part_roles(&self) -> &[ComponentRole] {
        self.list.part_roles()
    }

    fn mount_model(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedModel<ListModel>> {
        self.mount_tiles(model, ctx)
    }
}

impl List for TilesComponent {
    fn mount_list(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedList<ListModel>> {
        self.mount_tiles(model, ctx)
    }
}

impl Tiles for TilesComponent {
    fn mount_tiles(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedTiles<ListModel>> {
        // the end of a row stops the keyboard; the tiles of the room are told by the host (`arrange`)
        let focus = FocusShape::new(Wrap::Stop);
        Box::new(MountedTilesView::over(
            self.list.mount_list(model, ctx),
            focus,
        ))
    }
}

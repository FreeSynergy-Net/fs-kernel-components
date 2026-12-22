//! The block `table` of the catalog on the list.
//!
//! Pattern: Factory (catalog entry) + Decorator – the entry is the list entry made of the block `table`; the mount is the list's
//! mount with the widths added. The rows come through [`ListBinding::of`](crate::list::ListBinding::of) of the same block.

use fs_components_catalog::BlockSpec;
use fs_components_core::flat::{FlatComponent, FlatCtx, MountedModel, Widget};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_kernel_types::KindKey;
use fs_kernel_types::TypeProblem;

use super::mounted::MountedTableView;
use super::{MountedTable, Table};
use crate::list::{List, ListComponent, ListModel, MountedList};

/// Pattern: Factory (catalog entry) – the `table` component: the list entry under the name of the block `table`.
#[derive(Clone)]
pub struct TableComponent {
    list: ListComponent,
}

impl TableComponent {
    /// The entry of `block` (the block `table` of the contract).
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

impl Component for TableComponent {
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

impl FlatComponent for TableComponent {}

impl Widget for TableComponent {
    type Model = ListModel;

    fn part_roles(&self) -> &[ComponentRole] {
        self.list.part_roles()
    }

    fn mount_model(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedModel<ListModel>> {
        self.mount_table(model, ctx)
    }
}

impl List for TableComponent {
    fn mount_list(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedList<ListModel>> {
        self.mount_table(model, ctx)
    }
}

impl Table for TableComponent {
    fn mount_table(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedTable<ListModel>> {
        Box::new(MountedTableView::over(self.list.mount_list(model, ctx)))
    }
}

//! The block `grid-table` of the catalog on the table.
//!
//! Pattern: Decorator (catalog entry) – the entry is the table entry made of the block `grid-table` (which `extends` `table`).

use fs_components_catalog::BlockSpec;
use fs_components_core::flat::{FlatComponent, FlatCtx, MountedModel, Widget};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_kernel_types::{KindKey, TypeProblem};

use super::GridTable;
use crate::list::{List, ListModel, MountedList};
use crate::table::kind::{MountedTable, Table, TableComponent};

/// Pattern: Decorator (catalog entry) – the `grid-table` component: the table entry under the name of the block `grid-table`.
#[derive(Clone)]
pub struct GridTableComponent {
    table: TableComponent,
}

impl GridTableComponent {
    /// The entry of `block` (the block `grid-table` of the contract).
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block name or a command slot breaks the word rule (a contract word cannot).
    pub fn of(block: &BlockSpec) -> Result<Self, TypeProblem> {
        Ok(Self {
            table: TableComponent::of(block)?,
        })
    }

    /// The capabilities its block declares (`has`).
    #[must_use]
    pub fn declares(&self) -> &[KindKey] {
        self.table.declares()
    }
}

impl Component for GridTableComponent {
    fn name(&self) -> &ComponentName {
        self.table.name()
    }

    fn families(&self) -> &[Family] {
        self.table.families()
    }

    fn serves(&self) -> &[Serves] {
        self.table.serves()
    }

    fn commands(&self) -> &[CommandSlot] {
        self.table.commands()
    }
}

impl FlatComponent for GridTableComponent {}

impl Widget for GridTableComponent {
    type Model = ListModel;

    fn part_roles(&self) -> &[ComponentRole] {
        self.table.part_roles()
    }

    fn mount_model(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedModel<ListModel>> {
        self.table.mount_table(model, ctx)
    }
}

impl List for GridTableComponent {
    fn mount_list(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedList<ListModel>> {
        self.table.mount_table(model, ctx)
    }
}

impl Table for GridTableComponent {
    fn mount_table(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedTable<ListModel>> {
        self.table.mount_table(model, ctx)
    }
}

impl GridTable for GridTableComponent {
    fn mount_grid_table(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedTable<ListModel>> {
        self.table.mount_table(model, ctx)
    }
}

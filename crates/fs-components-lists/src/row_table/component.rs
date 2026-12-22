//! The block `row-table` of the catalog on the table.
//!
//! Pattern: Decorator (catalog entry) – the entry is the table entry made of the block `row-table` (which `extends` `table`); the mount
//! is the table's mount with the columns, the sort and the head added. The person's choice of columns is kept by a [`ColumnStore`].

use std::sync::Arc;

use fs_components_catalog::BlockSpec;
use fs_components_core::flat::{FlatComponent, FlatCtx, MountedModel, Widget};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_components_form::view_choice::ViewName;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{KindKey, TypeProblem};

use super::mounted::{MountedRowTableHandle, titles_of};
use super::{
    ColumnDefault, ColumnDefaults, ColumnStore, LayoutKeeper, MemoryStore, MountedRowTable,
    RowTable, RowTableState, WidthLimits,
};
use crate::list::{List, ListModel, MountedList};
use crate::table::kind::{MountedTable, Table, TableComponent};
use fs_components_form::sorting::ColumnKey;

/// The view name a row-table keeps its columns under when the host names none.
const DEFAULT_VIEW: &str = "row-table";

/// Pattern: Decorator (catalog entry) – the `row-table` component: the table entry under the name of the block `row-table`.
#[derive(Clone)]
pub struct RowTableComponent {
    table: TableComponent,
    store: Arc<dyn ColumnStore>,
    view: ViewName,
    limits: WidthLimits,
}

impl RowTableComponent {
    /// The entry of `block` (the block `row-table` of the contract), keeping the columns in memory until the host gives a store.
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block name or a command slot breaks the word rule (a contract word cannot).
    pub fn of(block: &BlockSpec) -> Result<Self, TypeProblem> {
        Ok(Self {
            table: TableComponent::of(block)?,
            store: Arc::new(MemoryStore::default()),
            view: ViewName::parse(DEFAULT_VIEW)?,
            limits: WidthLimits::standard(),
        })
    }

    /// Keep the person's columns in `store` under `view`.
    #[must_use]
    pub fn keeping(mut self, store: Arc<dyn ColumnStore>, view: ViewName) -> Self {
        self.store = store;
        self.view = view;
        self
    }

    /// The capabilities its block declares (`has`).
    #[must_use]
    pub fn declares(&self) -> &[KindKey] {
        self.table.declares()
    }

    /// The keeper of this view over the parts of `model` (the description's columns; the first is kept shown).
    fn keeper_for(&self, model: &ListModel) -> Option<Arc<LayoutKeeper>> {
        let columns = model
            .parts()
            .iter()
            .enumerate()
            .map(|(at, spec)| {
                let column = ColumnDefault::new(ColumnKey::of(spec.part().clone()));
                if at == 0 { column.kept_shown() } else { column }
            })
            .collect();
        let defaults = ColumnDefaults::new(columns).ok()?;
        Some(Arc::new(LayoutKeeper::open(
            self.view.clone(),
            defaults,
            self.limits,
            Arc::clone(&self.store),
        )))
    }
}

impl Component for RowTableComponent {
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

impl FlatComponent for RowTableComponent {}

impl Widget for RowTableComponent {
    type Model = ListModel;

    fn part_roles(&self) -> &[ComponentRole] {
        self.table.part_roles()
    }

    fn mount_model(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedModel<ListModel>> {
        self.mount_row_table_of(model, ctx)
    }
}

impl List for RowTableComponent {
    fn mount_list(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedList<ListModel>> {
        self.mount_row_table_of(model, ctx)
    }
}

impl Table for RowTableComponent {
    fn mount_table(&self, model: ListModel, ctx: FlatCtx) -> Box<dyn MountedTable<ListModel>> {
        self.mount_row_table_of(model, ctx)
    }
}

impl RowTable for RowTableComponent {
    fn mount_row_table(
        &self,
        model: ListModel,
        ctx: FlatCtx,
        columns: Arc<LayoutKeeper>,
    ) -> Box<dyn MountedRowTable<ListModel>> {
        let titles = titles_of(&model, &ctx.draw);
        let state = Arc::new(RowTableState::new(columns, ctx.draw.write.clone()));
        let draw = ctx.draw.clone();
        let table = self.table.mount_table(model, ctx);
        Box::new(MountedRowTableHandle::over(table, state, titles, draw))
    }
}

impl RowTableComponent {
    /// The mount every path of `Widget`, `List` and `Table` takes: the keeper is made of the parts of the model.
    fn mount_row_table_of(
        &self,
        model: ListModel,
        ctx: FlatCtx,
    ) -> Box<dyn MountedRowTable<ListModel>> {
        let keeper = self.keeper_for(&model).unwrap_or_else(|| {
            // a model without parts has no columns to choose: the keeper of one column "label" keeps the shape
            let only = ColumnDefaults::new(vec![ColumnDefault::new(ColumnKey::of(
                fs_kernel_types::value_kind::PartName::parse("label").expect("a part word"),
            ))])
            .expect("one shown column");
            Arc::new(LayoutKeeper::open(
                self.view.clone(),
                only,
                self.limits,
                Arc::clone(&self.store),
            ))
        });
        self.mount_row_table(model, ctx, keeper)
    }
}

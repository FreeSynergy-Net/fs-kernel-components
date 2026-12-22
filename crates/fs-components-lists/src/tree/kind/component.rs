//! The block `tree` of the catalog on the list.
//!
//! Pattern: Factory (catalog entry) + Decorator – the entry is the list entry made of the block `tree`; the mount is the list's
//! mount over a [`TreeModel`] with the edges and the closed parents added.

use fs_components_catalog::BlockSpec;
use fs_components_core::flat::{FlatComponent, FlatCtx, MountedModel, Widget};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Family, Serves,
};
use fs_kernel_types::KindKey;
use fs_kernel_types::TypeProblem;

use super::mounted::MountedTreeView;
use super::{MountedTree, Tree, TreeModel};
use crate::list::{List, ListComponent, MountedList};

/// Pattern: Factory (catalog entry) – the `tree` component: the list entry under the name of the block `tree`.
#[derive(Clone)]
pub struct TreeComponent {
    list: ListComponent,
}

impl TreeComponent {
    /// The entry of `block` (the block `tree` of the contract).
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

impl Component for TreeComponent {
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

impl FlatComponent for TreeComponent {}

impl Widget for TreeComponent {
    type Model = TreeModel;

    fn part_roles(&self) -> &[ComponentRole] {
        self.list.part_roles()
    }

    fn mount_model(&self, model: TreeModel, ctx: FlatCtx) -> Box<dyn MountedModel<TreeModel>> {
        self.mount_tree(model, ctx)
    }
}

impl List for TreeComponent {
    fn mount_list(&self, model: TreeModel, ctx: FlatCtx) -> Box<dyn MountedList<TreeModel>> {
        self.mount_tree(model, ctx)
    }
}

impl Tree for TreeComponent {
    fn mount_tree(&self, model: TreeModel, ctx: FlatCtx) -> Box<dyn MountedTree<TreeModel>> {
        let items = self.list.mount_over(model.clone(), ctx);
        Box::new(MountedTreeView::over(items, &model))
    }
}

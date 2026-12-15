//! One mounted tree.
//!
//! Pattern: Decorator (instance) – a mounted list over a [`TreeModel`] plus the edges and the closed parents; everything else is
//! the list's, told through.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{MountedFlat, MountedModel};
use fs_components_form::capability::{
    Capabilities, Done, Edges, Links, Listed, Pages, Paging, Selection, ShowsMany, Told,
};
use fs_components_form::component::{Mounted, Room, ViewState};
use fs_components_form::key::KeyEvent;
use fs_components_form::state::{HasState, States};

use super::{Collapsed, MountedTree, TreeModel};
use crate::list::MountedList;

/// Pattern: Decorator (instance) – the handle of a mounted tree.
pub(super) struct MountedTreeView {
    list: Box<dyn MountedList<TreeModel>>,
    edges: Edges,
    collapsed: Collapsed,
}

impl MountedTreeView {
    /// The tree over the mounted `list`, its edges told from `model`.
    pub(super) fn over(list: Box<dyn MountedList<TreeModel>>, model: &TreeModel) -> Self {
        let edges = Edges::new();
        let _told = edges.renew(&model.listing());
        Self {
            list,
            edges,
            collapsed: Collapsed::default(),
        }
    }
}

impl Mounted for MountedTreeView {
    fn capabilities(&self) -> Capabilities<'_> {
        // what the list reports is told through, never copied; the tree adds its own capability
        self.list.capabilities().with_links(self)
    }

    /// What the list parks plus the closed parents.
    fn parked(&self) -> ViewState {
        let mut view = self.list.parked();
        view.0.extend(self.collapsed.keep().0);
        view
    }

    /// Both take back their part of the view.
    fn unpark(&self, view: &ViewState) -> Told {
        let own = self.collapsed.take_over(view);
        match self.list.unpark(view) {
            // a list that parks nothing has nothing to say
            Told::Nothing => own,
            told => told.and(own, |a, b| if a == Done::Changed { a } else { b }),
        }
    }
}

impl HasState for MountedTreeView {
    fn states(&self) -> &States {
        self.list.states()
    }
}

impl ShowsMany for MountedTreeView {
    fn many(&self) -> &Selection {
        self.list.many()
    }
}

impl Pages for MountedTreeView {
    fn paging(&self) -> &Paging {
        self.list.paging()
    }
}

impl Links for MountedTreeView {
    fn edges(&self) -> &Edges {
        &self.edges
    }
}

impl MountedFlat for MountedTreeView {
    fn build(&self, room: Room) -> Div {
        div().class("fs-tree").child(self.list.build(room))
    }

    fn key(&self, key: KeyEvent) -> Told {
        self.list.key(key)
    }
}

impl MountedModel<TreeModel> for MountedTreeView {
    /// The model after a change: the list keeps its current and selection, the edges are replaced (the module's data is the
    /// truth), the closed parents stay.
    fn refresh_model(&self, model: TreeModel) -> Told {
        let listing = model.listing();
        let items = self.list.refresh_model(model);
        items.and(self.edges.renew(&listing), |a, b| {
            if a == Done::Changed { a } else { b }
        })
    }
}

impl MountedTree<TreeModel> for MountedTreeView {
    fn collapsed(&self) -> &Collapsed {
        &self.collapsed
    }
}

//! One mounted table.
//!
//! Pattern: Decorator (instance) – a mounted list plus the widths of the columns; everything else is the list's, told through.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{MountedFlat, MountedModel};
use fs_components_form::capability::{
    Capabilities, Done, Pages, Paging, Selection, ShowsMany, Told,
};
use fs_components_form::component::{Mounted, Room, ViewState};
use fs_components_form::key::KeyEvent;
use fs_components_form::state::{HasState, States};

use super::{ColumnWidths, MountedTable};
use crate::list::{ListShaped, MountedList};

/// Pattern: Decorator (instance) – the handle of a mounted table over the model `M`.
pub(super) struct MountedTableView<M: ListShaped + Send + 'static> {
    list: Box<dyn MountedList<M>>,
    widths: ColumnWidths,
}

impl<M: ListShaped + Send + 'static> MountedTableView<M> {
    /// The table over the mounted `list`.
    pub(super) fn over(list: Box<dyn MountedList<M>>) -> Self {
        Self {
            list,
            widths: ColumnWidths::default(),
        }
    }
}

impl<M: ListShaped + Send + 'static> Mounted for MountedTableView<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        // what the list reports is told through, never copied
        self.list.capabilities()
    }

    /// What the list parks plus the widths.
    fn parked(&self) -> ViewState {
        let mut view = self.list.parked();
        view.0.extend(self.widths.keep().0);
        view
    }

    /// Both take back their part of the view.
    fn unpark(&self, view: &ViewState) -> Told {
        let own = self.widths.take_over(view);
        match self.list.unpark(view) {
            // a list that parks nothing has nothing to say
            Told::Nothing => own,
            told => told.and(own, |a, b| if a == Done::Changed { a } else { b }),
        }
    }
}

impl<M: ListShaped + Send + 'static> HasState for MountedTableView<M> {
    fn states(&self) -> &States {
        self.list.states()
    }
}

impl<M: ListShaped + Send + 'static> ShowsMany for MountedTableView<M> {
    fn many(&self) -> &Selection {
        self.list.many()
    }
}

impl<M: ListShaped + Send + 'static> Pages for MountedTableView<M> {
    fn paging(&self) -> &Paging {
        self.list.paging()
    }
}

impl<M: ListShaped + Send + 'static> MountedFlat for MountedTableView<M> {
    fn build(&self, room: Room) -> Div {
        div().class("fs-table").child(self.list.build(room))
    }

    fn key(&self, key: KeyEvent) -> Told {
        self.list.key(key)
    }
}

impl<M: ListShaped + Send + 'static> MountedModel<M> for MountedTableView<M> {
    fn refresh_model(&self, model: M) -> Told {
        self.list.refresh_model(model)
    }
}

impl<M: ListShaped + Send + 'static> MountedTable<M> for MountedTableView<M> {
    fn widths(&self) -> &ColumnWidths {
        &self.widths
    }
}

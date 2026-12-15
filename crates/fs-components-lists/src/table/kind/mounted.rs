//! One mounted table.
//!
//! Pattern: Decorator (instance) – a mounted list plus the widths of the columns; everything else is the list's, told through.

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{MountedFlat, MountedModel};
use fs_components_form::capability::{Capabilities, Pages, Paging, Selection, ShowsMany, Told};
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
        Capabilities::NONE.with_shows_many(self).with_pages(self)
    }

    fn parked(&self) -> ViewState {
        self.widths.keep()
    }

    fn unpark(&self, view: &ViewState) -> Told {
        self.widths.take_over(view)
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
        div()
            .class("fs-table")
            .attr("role", "table")
            .child(self.list.build(room))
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

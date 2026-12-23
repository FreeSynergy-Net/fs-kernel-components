//! One mounted row-table.
//!
//! Pattern: Decorator (instance) – a mounted table plus the columns and the sort; everything else is the table's, told through. The
//! head is drawn above the rows of the table; the rows keep the order of the source until the source answers a sort.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{MountedFlat, MountedModel};
use fs_components_form::capability::{
    Capabilities, Pages, Paging, Selection, ShowsMany, Sorts, Told,
};
use fs_components_form::component::{Mounted, Room, ViewState};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::key::KeyEvent;
use fs_components_form::sorting::{ColumnKey, SortProblem, Sorting};
use fs_components_form::state::{HasState, States};
use fs_kernel_types::contract_name::CheckedName;

use super::{HeadParts, LayoutKeeper, RowTableState, RowTableView, head_row};
use crate::list::{ListModel, ListShaped};
use crate::table::kind::{ColumnWidth, ColumnWidths, MountedTable};

/// Pattern: Decorator (instance) – the handle of a mounted row-table.
pub(super) struct MountedRowTableHandle<M: ListShaped + Send + 'static> {
    table: Box<dyn MountedTable<M>>,
    state: Arc<RowTableState>,
    titles: Arc<Vec<(ColumnKey, String)>>,
    ctx: DrawCtx,
}

impl<M: ListShaped + Send + 'static> MountedRowTableHandle<M> {
    pub(super) fn over(
        table: Box<dyn MountedTable<M>>,
        state: Arc<RowTableState>,
        titles: Vec<(ColumnKey, String)>,
        ctx: DrawCtx,
    ) -> Self {
        Self {
            table,
            state,
            titles: Arc::new(titles),
            ctx,
        }
    }
}

impl<M: ListShaped + Send + 'static> Mounted for MountedRowTableHandle<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        self.table.capabilities().with_sorts(self)
    }

    fn parked(&self) -> ViewState {
        self.table.parked()
    }

    fn unpark(&self, view: &ViewState) -> Told {
        self.table.unpark(view)
    }
}

impl<M: ListShaped + Send + 'static> HasState for MountedRowTableHandle<M> {
    fn states(&self) -> &States {
        self.table.states()
    }
}

impl<M: ListShaped + Send + 'static> ShowsMany for MountedRowTableHandle<M> {
    fn many(&self) -> &Selection {
        self.table.many()
    }
}

impl<M: ListShaped + Send + 'static> Pages for MountedRowTableHandle<M> {
    fn paging(&self) -> &Paging {
        self.table.paging()
    }
}

impl<M: ListShaped + Send + 'static> MountedFlat for MountedRowTableHandle<M> {
    fn build(&self, room: Room) -> Div {
        let layout = self.state.keeper().layout();
        let widths: Vec<(ColumnKey, f32)> = layout
            .shown()
            .into_iter()
            .map(|k| (k.clone(), f32::from(layout.drawn_width(k).pixels())))
            .collect();
        let parts = HeadParts {
            state: Arc::clone(&self.state),
            titles: Arc::clone(&self.titles),
            ctx: self.ctx.clone(),
            repaint: Arc::new(|| {}),
            id: "row-table".to_owned(),
        };
        div()
            .class("fs-table")
            .attr("role", "table")
            .child(head_row(&parts, &widths))
            .child(self.table.build(room))
    }

    fn key(&self, key: KeyEvent) -> Told {
        self.table.key(key)
    }
}

impl<M: ListShaped + Send + 'static> MountedModel<M> for MountedRowTableHandle<M> {
    fn refresh_model(&self, model: M) -> Told {
        // the rows come in the order of the source, always
        self.table.refresh_model(model)
    }
}

impl<M: ListShaped + Send + 'static> MountedTable<M> for MountedRowTableHandle<M> {
    fn widths(&self) -> &ColumnWidths {
        self.table.widths()
    }

    /// The person's width goes to the layout (kept in the store); the base's parked widths follow.
    fn widen(&self, part: &fs_kernel_types::value_kind::PartName, width: ColumnWidth) -> Told {
        let key = ColumnKey::of(part.clone());
        let _ = self.state.keeper().resize(&key, width);
        self.table.widen(part, width)
    }
}

impl<M: ListShaped + Send + 'static> Sorts for MountedRowTableHandle<M> {
    fn sorting(&self) -> &Sorting {
        self.state.sorting()
    }
}

impl<M: ListShaped + Send + 'static> RowTableView for MountedRowTableHandle<M> {
    fn columns(&self) -> &LayoutKeeper {
        self.state.keeper()
    }

    /// The press goes to the host (asked, then told); only an accepted sort shows.
    fn press_head(&self, column: &ColumnKey) -> Result<Told, SortProblem> {
        self.state.press(column)
    }
}

/// The titles of the columns of a list model: the words of the text each part names, in the reader's language.
pub(super) fn titles_of(model: &ListModel, ctx: &DrawCtx) -> Vec<(ColumnKey, String)> {
    model
        .parts()
        .iter()
        .map(|spec| {
            let key = ColumnKey::of(spec.part().clone());
            let said = (ctx.say)(spec.label().as_str());
            let words = if said.is_empty() {
                key.as_str().to_owned()
            } else {
                said
            };
            (key, words)
        })
        .collect()
}

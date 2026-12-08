//! The table as a [`FormView`] of the form `rows`: the columns and cells come from `rows_form` (shared with the grid). A row is a
//! record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`]).
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a [`Table`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::row_commands::ChoosingRows;

use super::Table;
use crate::live::Live;
use crate::marked::Marked;
use crate::rows_form::{columns_and_cells, rows_room};

/// The widget this view is (`widget` of the block `table`).
pub const WIDGET: &str = "Table";

unit_view! {
    /// The view of the block `table`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedTable {
            held: Arc::new(Mutex::new(input)),
            ctx: Arc::new(ctx),
            live: Live::new(),
        })
    }
}

struct MountedTable {
    held: Arc<Mutex<FormInput>>,
    ctx: Arc<DrawCtx>,
    live: Live,
}

impl BlincMounted for MountedTable {
    fn build(&self, width: f32, _height: f32) -> Div {
        let (held, ctx, live) = (
            Arc::downgrade(&self.held),
            Arc::downgrade(&self.ctx),
            self.live,
        );
        self.live.view("table", move || {
            let (Some(held), Some(ctx)) = (held.upgrade(), ctx.upgrade()) else {
                return div();
            };
            let ctx = &*ctx;
            let input = held.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let (cols, rows) = columns_and_cells(&input, ctx);
            let room = rows_room(width, cols.len());
            let marks = Marked::of(&input, ctx);
            let (keys, cells): (Vec<String>, Vec<Vec<String>>) = rows.into_iter().unzip();
            let marks = keys.iter().map(|k| marks.mark(k).cloned()).collect();
            let table = Table::new(cols, cells)
                .marked(marks)
                .id("rows")
                .rows_of(keys, Arc::new(ChoosingRows::in_window(ctx)), live)
                .fitted_to(room);
            div().w(width).child(table.build())
        })
    }
}

impl Mounted for MountedTable {
    fn refresh(&self, input: FormInput) {
        let before = std::mem::replace(
            &mut *self.held.lock().unwrap_or_else(PoisonError::into_inner),
            input.clone(),
        );
        ChoosingRows::in_window(&self.ctx).drop_removed(&before.rows, &input);
        self.live.refresh_now();
    }
}

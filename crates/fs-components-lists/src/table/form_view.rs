//! The table as a [`FormView`] of the form `rows`: the columns and cells come through the list binding (`ListBinding::read_rows`; a form it refuses is told as a notice). A row is a
//! record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`]).
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a [`Table`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_core::row_commands::ChoosingRows;
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, Mounted};
use fs_components_form::unit_view;

use super::Table;
use crate::list::ListBinding;
use crate::live::Live;
use crate::marked::Marked;
use crate::measure_watch::MeasureWatch;
use crate::refused_notice::refused_notice;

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
            ctx,
            live: Live::new(),
            watch: MeasureWatch::default(),
        })
    }
}

struct MountedTable {
    held: Arc<Mutex<FormInput>>,
    ctx: DrawCtx,
    live: Live,
    watch: MeasureWatch,
}

impl BlincMounted for MountedTable {
    fn build(&self, width: f32, _height: f32) -> Div {
        let (held, ctx, live) = (Arc::clone(&self.held), self.ctx.clone(), self.live);
        // a region keeps what it drew until its state changes and a resize changes none: a new width tells it to draw again
        if self.watch.changed(&format!("{:x}", width.to_bits())) {
            self.live.refresh_now();
        }
        self.live.view("table", move || {
            let input = held.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let read = match ListBinding::read_rows(&input, &ctx) {
                Ok(read) => read,
                Err(refused) => {
                    return div().w(width).child(refused_notice(&ctx, &refused).build());
                }
            };
            let (cols, rows) = (read.columns, read.rows);
            let room = width;
            let marks = Marked::of(&input, &ctx);
            let (keys, cells): (Vec<String>, Vec<Vec<String>>) = rows.into_iter().unzip();
            let marks = keys.iter().map(|k| marks.mark(k).cloned()).collect();
            let table = Table::new(cols, cells)
                .marked(marks)
                .id("rows")
                .rows_of(keys, Arc::new(ChoosingRows::in_window(&ctx)), live)
                .fitted_to(room);
            div().w(width).overflow_clip().child(table.build())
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

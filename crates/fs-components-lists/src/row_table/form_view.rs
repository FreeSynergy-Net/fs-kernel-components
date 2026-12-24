//! The block `row-table` as a [`FormView`] of the form `rows`: the columns and cells come through the list binding (like the old
//! `table` view), the head is the row-table's own (arrows, chooser, drag), the rows report `activate` and `menu` like every row view.
//!
//! The rows are drawn in the order the source gave them; a press on a head is REPORTED (trigger `sort`), the source sorts and the form
//! comes again in its new order. The person's choice of columns is kept by a [`ColumnStore`] the host gives ([`View::keeping`]); a view
//! made with [`View::default`] keeps it for the run only.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a head and a [`Table`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_core::row_commands::ChoosingRows;
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, FormView, Mounted};
use fs_components_form::sorting::{ColumnKey, ColumnSort};
use fs_components_form::view_choice::ViewName;
use fs_kernel_types::contract_name::CheckedName;

use super::{
    ColumnDefault, ColumnDefaults, ColumnStore, HeadParts, LayoutKeeper, MemoryStore,
    RowTableState, WidthLimits, head_row, words,
};
use crate::grid::Column;
use crate::list::ListBinding;
use crate::live::Live;
use crate::marked::Marked;
use crate::refused_notice::refused_notice;
use crate::table::Table;

/// The widget this view is (`widget` of the block `row-table`).
pub const WIDGET: &str = "RowTable";

/// The view name the columns are kept under when the place names none.
const DEFAULT_VIEW: &str = "row-table";

/// The view of the block `row-table`.
#[derive(Clone)]
pub struct View {
    store: Arc<dyn ColumnStore>,
    sort: Option<ColumnSort>,
}

impl Default for View {
    fn default() -> Self {
        Self::keeping(Arc::new(MemoryStore::default()))
    }
}

impl View {
    /// A view that keeps the person's columns in `store`.
    #[must_use]
    pub fn keeping(store: Arc<dyn ColumnStore>) -> Self {
        Self { store, sort: None }
    }

    /// The view of a window that comes back with its rows already sorted by the source (a restored view): the arrow shows it.
    #[must_use]
    pub fn sorted_by(mut self, sort: ColumnSort) -> Self {
        self.sort = Some(sort);
        self
    }
}

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let state = state_of(&ListBinding::columns_of(&input, &ctx), &self.store, &ctx);
        if let (Some(state), Some(sort)) = (&state, &self.sort) {
            let _ = state.sorting().set(Some(sort.clone()));
        }
        Box::new(MountedRowTable {
            held: Arc::new(Mutex::new(input)),
            ctx,
            live: Live::new(),
            state,
            watch: crate::measure_watch::MeasureWatch::default(),
        })
    }
}

/// The columns and sort of this view; none if no column has a key the layout can use (the plain table is drawn then).
fn state_of(
    columns: &[Column],
    store: &Arc<dyn ColumnStore>,
    ctx: &DrawCtx,
) -> Option<Arc<RowTableState>> {
    let defaults: Vec<ColumnDefault> = columns
        .iter()
        .filter_map(|c| ColumnKey::parse(&c.key).ok())
        .enumerate()
        .map(|(at, key)| {
            let column = ColumnDefault::new(key);
            if at == 0 { column.kept_shown() } else { column }
        })
        .collect();
    let defaults = ColumnDefaults::new(defaults).ok()?;
    let view = ViewName::parse(ctx.place.scope_name())
        .or_else(|_| ViewName::parse(DEFAULT_VIEW))
        .ok()?;
    let keeper = LayoutKeeper::open(view, defaults, WidthLimits::standard(), Arc::clone(store));
    Some(Arc::new(RowTableState::new(
        Arc::new(keeper),
        ctx.write.clone(),
    )))
}

struct MountedRowTable {
    held: Arc<Mutex<FormInput>>,
    ctx: DrawCtx,
    live: Live,
    state: Option<Arc<RowTableState>>,
    watch: crate::measure_watch::MeasureWatch,
}

impl BlincMounted for MountedRowTable {
    fn build(&self, width: f32, _height: f32) -> Div {
        let (held, ctx, live, state) = (
            Arc::clone(&self.held),
            self.ctx.clone(),
            self.live,
            self.state.clone(),
        );
        // as `table`: a new width tells the region to draw again
        if self.watch.changed(&format!("{:x}", width.to_bits())) {
            self.live.refresh_now();
        }
        self.live.view("row-table", move || {
            let input = held.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let legacy = match ListBinding::read_rows(&input, &ctx) {
                Ok(read) => read,
                Err(refused) => {
                    return div()
                        .class("fs-row-table")
                        .w(width)
                        .child(refused_notice(&ctx, &refused).build());
                }
            };
            let (marks, keys, rows) = {
                let marks = Marked::of(&input, &ctx);
                let (keys, rows): (Vec<String>, Vec<Vec<String>>) = legacy.rows.into_iter().unzip();
                let marks = keys.iter().map(|k| marks.mark(k).cloned()).collect();
                (marks, keys, rows)
            };
            let events = Arc::new(ChoosingRows::in_window(&ctx));
            let Some(state) = state.clone() else {
                // no column key the layout can use: the plain table, rows in the source's order
                let table = Table::new(legacy.columns, rows)
                    .marked(marks)
                    .id("rows")
                    .rows_of(keys, events, live);
                return div().class("fs-row-table").w(width).child(table.build());
            };
            if state.keeper().take_not_read().is_some() {
                ctx.overlays
                    .toast(&words::say(&ctx, "row-table.layout-not-read"), false);
            }
            let layout = state.keeper().layout();
            let chosen: Vec<(usize, ColumnKey)> = layout
                .shown()
                .into_iter()
                .filter_map(|k| {
                    legacy
                        .columns
                        .iter()
                        .position(|c| c.key == k.as_str())
                        .map(|at| (at, k.clone()))
                })
                .collect();
            let cols: Vec<Column> = chosen
                .iter()
                .map(|(at, _)| legacy.columns[*at].clone())
                .collect();
            let cells: Vec<Vec<String>> = rows
                .iter()
                .map(|row| {
                    chosen
                        .iter()
                        .map(|(at, _)| row.get(*at).cloned().unwrap_or_default())
                        .collect()
                })
                .collect();
            let widths: Vec<(ColumnKey, f32)> = chosen
                .iter()
                .map(|(_, k)| (k.clone(), f32::from(layout.drawn_width(k).pixels())))
                .collect();
            let titles: Vec<(ColumnKey, String)> = legacy
                .columns
                .iter()
                .filter_map(|c| Some((ColumnKey::parse(&c.key).ok()?, c.label.clone())))
                .collect();
            let parts = HeadParts {
                state,
                titles: Arc::new(titles),
                ctx: ctx.clone(),
                repaint: Arc::new(move || live.refresh_now()),
                id: "rows".to_owned(),
            };
            let pixels: Vec<f32> = widths.iter().map(|(_, w)| *w).collect();
            let table = Table::new(cols, cells)
                .marked(marks)
                .id("rows")
                .rows_of(keys, events, live)
                .widths(pixels)
                .head_with(Arc::new(move || head_row(&parts, &widths)));
            div().class("fs-row-table").w(width).child(table.build())
        })
    }
}

impl Mounted for MountedRowTable {
    fn refresh(&self, input: FormInput) {
        let before = std::mem::replace(
            &mut *self.held.lock().unwrap_or_else(PoisonError::into_inner),
            input.clone(),
        );
        ChoosingRows::in_window(&self.ctx).drop_removed(&before.rows, &input);
        self.live.refresh_now();
    }
}

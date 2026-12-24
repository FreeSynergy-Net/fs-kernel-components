//! The grid as a [`FormView`] of the form `rows`: the same columns and cells as the table (read through the list binding, `ListBinding::read_rows`; a form it refuses is told as a notice), walked cell by cell with the keys.
//!
//! A row is a record: it reports the choice to the page scope and sends `activate` and `menu` ([`ChoosingRows`]).
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, a [`Grid`] out); the keys of the host go on to [`Grid::press`].

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_core::row_commands::ChoosingRows;
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_view::{DrawCtx, Mounted};
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::unit_view;

use super::{Grid, Row};
use fs_components_core::states::Alert;

use crate::list::ListBinding;
use crate::marked::Marked;
use crate::measure_watch::MeasureWatch;
use crate::refused_notice::refused_notice;

/// The widget this view is (`widget` of the block `grid`).
pub const WIDGET: &str = "Grid";

unit_view! {
    /// The view of the block `grid`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let grid = make(&input, &ctx);
        Box::new(MountedGrid(
            Mutex::new((ctx, grid, input.rows)),
            MeasureWatch::default(),
        ))
    }
}

/// The grid over `input`, or the notice that tells why the binding refuses the form.
fn make(input: &FormInput, ctx: &DrawCtx) -> Result<Grid, Alert> {
    let read =
        ListBinding::read_rows(input, ctx).map_err(|refused| refused_notice(ctx, &refused))?;
    let cols = read.columns;
    let rows: Vec<Row> = read.rows.into_iter().map(|(k, c)| Row::new(k, c)).collect();
    let marks = Marked::of(input, ctx);
    Ok(Grid::new(cols, &rows)
        .id("rows")
        .lead_room(marks.lead())
        .cells(Arc::new(marks))
        .rows_of(Arc::new(ChoosingRows::in_window(ctx))))
}

/// The context, the grid and the records it shows; new data takes the place of the drawn grid (`Grid::in_place_of`).
struct MountedGrid(
    Mutex<(DrawCtx, Result<Grid, Alert>, Vec<FormRow>)>,
    MeasureWatch,
);

impl BlincMounted for MountedGrid {
    fn build(&self, width: f32, _height: f32) -> Div {
        let shown = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone();
        let grid = match shown {
            Ok(grid) => grid.fitted_to(width),
            Err(notice) => return div().w(width).child(notice.build()),
        };
        // the rows keep what they drew until their state changes: a new measure tells them to draw again
        if self.1.changed(&grid.measure()) {
            grid.live.refresh_now();
        }
        div().w(width).overflow_clip().child(grid.build())
    }
}

impl Mounted for MountedGrid {
    fn refresh(&self, input: FormInput) {
        let (choosing, before) = {
            let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let fresh = make(&input, &held.0);
            held.1 = match (fresh, &held.1) {
                (Ok(fresh), Ok(old)) => Ok(fresh.in_place_of(old)),
                (fresh, _) => fresh,
            };
            let before = std::mem::replace(&mut held.2, input.rows.clone());
            (ChoosingRows::in_window(&held.0), before)
        };
        // told outside the lock: whoever hears the choice may draw this grid at once
        choosing.drop_removed(&before, &input);
    }

    fn key(&self, key: Key) -> bool {
        let shown = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone();
        shown.is_ok_and(|grid| grid.press(KeyEvent::new(key)))
    }
}

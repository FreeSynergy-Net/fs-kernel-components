//! The head row of a row-table: the arrows, the press that sorts, the chooser and the drag.
//!
//! Pattern: Adapter (state to elements) – a head cell is a thing to press (the sort cycle), to right-click (the chooser of columns),
//! to drag (move the column) and has an edge to drag (the width); the keys do the same (Alt+Left/Right move, Shift+Left/Right widen,
//! Enter/Space sort). It tells the objects ([`RowTableState`]) and asks the owner to draw again; it decides nothing.

use std::sync::Arc;

use blinc_cn::components::context_menu::context_menu;
use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_components_core::form_view::DrawCtx;
use fs_components_form::capability::Told;
use fs_components_form::sorting::{ColumnKey, SortDirection, SortState};
use fs_types::contract_name::CheckedName;

use super::{ColumnLayout, HeadMetrics, Place, RowTableState};
use crate::keys::{Key, KeyEvent, bind_keys};
use crate::table::kind::ColumnWidth;

/// What the head needs from its owner.
#[derive(Clone)]
pub struct HeadParts {
    /// The columns and the sort.
    pub state: Arc<RowTableState>,
    /// Key and words of every column, hidden ones too.
    pub titles: Arc<Vec<(ColumnKey, String)>>,
    /// The window (menus, toasts, words).
    pub ctx: DrawCtx,
    /// Draw the table again.
    pub repaint: Arc<dyn Fn() + Send + Sync>,
    /// The id prefix of the table.
    pub id: String,
}

impl HeadParts {
    fn title(&self, key: &ColumnKey) -> String {
        self.titles
            .iter()
            .find(|(k, _)| k == key)
            .map_or_else(|| key.as_str().to_owned(), |(_, t)| t.clone())
    }

    /// Say a refusal to the person, then draw again.
    fn refused(&self, why: &impl std::fmt::Display) {
        self.ctx.overlays.toast(&why.to_string(), false);
    }

    fn done(&self) {
        (self.repaint)();
    }

    fn pressed(&self, key: &ColumnKey) {
        if let Ok(Told::No(reason)) = self.state.press(key) {
            self.refused(&(self.ctx.say)(reason.text().as_str()));
        }
        self.done();
    }

    fn change<T, E: std::fmt::Display>(&self, did: Result<T, E>) {
        if let Err(why) = did {
            self.refused(&why);
        }
        self.done();
    }
}

fn arrow(metrics: &HeadMetrics, state: SortState) -> &str {
    match state.direction() {
        Some(SortDirection::Ascending) => &metrics.arrow_ascending,
        Some(SortDirection::Descending) => &metrics.arrow_descending,
        None => "",
    }
}

/// The head row: one cell per shown column of the layout, `widths` in the same order.
pub fn head_row(parts: &HeadParts, widths: &[(ColumnKey, f32)]) -> Div {
    let metrics = HeadMetrics::standard();
    let sortable = parts.state.sortable();
    let mut row = div()
        .class("fs-table-head")
        .attr("role", "row")
        .flex_row()
        .h(metrics.height);
    for (key, width) in widths {
        let state = parts.state.sorting().state_of(key);
        let label = format!("{} {}", parts.title(key), arrow(metrics, state));
        let mut cell = div()
            .id(format!("{}-head-{key}", parts.id))
            .class("fs-row-table-head-cell")
            .attr("role", "columnheader")
            .attr(
                "aria-sort",
                match state.direction() {
                    Some(SortDirection::Ascending) => "ascending",
                    Some(SortDirection::Descending) => "descending",
                    None => "none",
                },
            )
            .w(*width)
            .relative()
            .child(text(label.trim_end().to_owned()).no_wrap().no_cursor());
        if state.direction().is_some() {
            cell = cell.class("fs-row-table-head-cell-sorted");
        }
        if sortable {
            let press = parts.clone();
            let column = key.clone();
            cell = cell
                .class("fs-row-table-head-cell-sortable")
                .on_click(move |_| press.pressed(&column));
        }
        cell = keyed(cell, parts, key, *width, sortable);
        cell = with_handles(cell, parts, key, *width);
        row = row.child(cell);
    }
    row
}

fn shown_after(layout: &ColumnLayout, key: &ColumnKey, places: isize) -> Option<Place> {
    let shown = layout.shown();
    let at = shown.iter().position(|k| *k == key)?;
    let to = at.saturating_add_signed(places).min(shown.len() - 1);
    if to == at {
        return None;
    }
    // moving right goes behind the target, moving left goes before it
    if to > at {
        shown
            .get(to + 1)
            .map_or(Some(Place::End), |k| Some(Place::Before((*k).clone())))
    } else {
        shown.get(to).map(|k| Place::Before((*k).clone()))
    }
}

fn move_by(parts: &HeadParts, key: &ColumnKey, places: isize) {
    let layout = parts.state.keeper().layout();
    if let Some(place) = shown_after(&layout, key, places) {
        parts.change(parts.state.keeper().move_to(key, &place));
    }
}

fn widen_to(parts: &HeadParts, key: &ColumnKey, pixels: f32) {
    // whole pixels, 1..=65535: the cast cannot lose more than the fraction
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let px = pixels.clamp(1.0, f32::from(u16::MAX)).round() as u16;
    if let Some(width) = ColumnWidth::of(px) {
        parts.change(parts.state.keeper().resize(key, width));
    }
}

fn keyed(cell: Div, parts: &HeadParts, key: &ColumnKey, width: f32, sortable: bool) -> Div {
    let (parts, key) = (parts.clone(), key.clone());
    let step = HeadMetrics::standard().step;
    let handler = Arc::new(move |event: KeyEvent| {
        match (event.key, event.alt, event.shift) {
            (Key::Left, true, _) => move_by(&parts, &key, -1),
            (Key::Right, true, _) => move_by(&parts, &key, 1),
            (Key::Left, false, true) => widen_to(&parts, &key, width - step),
            (Key::Right, false, true) => widen_to(&parts, &key, width + step),
            (Key::Enter | Key::Space | Key::Activate, false, _) if sortable => {
                parts.pressed(&key);
            }
            _ => return false,
        }
        true
    });
    bind_keys(cell.attr("tabindex", "0"), handler)
}

fn chooser(parts: &HeadParts, x: f32, y: f32) {
    let layout = parts.state.keeper().layout();
    let mut menu = context_menu().at(x, y);
    for key in layout.order() {
        let tick = if layout.is_shown(key) {
            "\u{2713}  "
        } else {
            "     "
        };
        let label = format!("{tick}{}", parts.title(key));
        if layout.is_shown(key) && !layout.can_hide(key) {
            menu = menu.item_disabled(label);
        } else {
            let (parts, key) = (parts.clone(), key.clone());
            let shown = layout.is_shown(&key);
            menu = menu.item(label, move || {
                let keeper = parts.state.keeper();
                parts.change(if shown {
                    keeper.hide(&key)
                } else {
                    keeper.show(&key)
                });
            });
        }
    }
    let parts = parts.clone();
    let _ = menu
        .separator()
        .item("Reset columns", move || {
            parts.change(parts.state.keeper().reset());
        })
        .show();
}

fn with_handles(cell: Div, parts: &HeadParts, key: &ColumnKey, width: f32) -> Div {
    let menu_parts = parts.clone();
    let cell = cell.on_right_click(move |ctx| chooser(&menu_parts, ctx.mouse_x, ctx.mouse_y));
    let (move_parts, move_key) = (parts.clone(), key.clone());
    let least = f32::from(move_parts.state.keeper().layout().least_width().pixels());
    let cell = cell.on_drag_end(move |ctx| {
        let places = (ctx.drag_delta_x / width.max(least)).round();
        // a whole number of places, a few at most: the cast cannot lose more than the fraction
        #[allow(clippy::cast_possible_truncation)]
        let places = places.clamp(-64.0, 64.0) as isize;
        if places != 0 {
            move_by(&move_parts, &move_key, places);
        }
    });
    let (edge_parts, edge_key) = (parts.clone(), key.clone());
    let metrics = HeadMetrics::standard();
    cell.child(
        div()
            .class("fs-row-table-edge")
            .absolute()
            .right(0.0)
            .top(0.0)
            .w(metrics.edge)
            .h(metrics.height)
            .on_drag_end(move |ctx| {
                widen_to(&edge_parts, &edge_key, width + ctx.drag_delta_x);
            }),
    )
}

//! The block `grid-table` as a [`FormView`] of the form `rows`: the existing `grid` view under the new widget name.
//!
//! Pattern: Adapter (Strangler Fig) – the view of the block `grid-table` mounts the old `grid` view (cell cursor, focus mark, optional
//! cell views); nothing of `grid` changes, no type is renamed. The focus mark of the cell is the style data of this kind (the grid sheet);
//! the cell edit of `EditableTable` is not wired yet.

use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::DrawCtx;
use fs_components_form::unit_view;

use crate::grid;

/// The widget this view is (`widget` of the block `grid-table`).
pub const WIDGET: &str = "GridTable";

unit_view! {
    /// The view of the block `grid-table`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        grid::form_view::View.mount(input, ctx)
    }
}

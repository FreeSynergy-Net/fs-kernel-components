//! The label of a record with the mark of its actor beside it, for every list of the form `rows`.
//!
//! Pattern: Strategy (a [`CellView`] that answers only for the label cells of marked records; every other cell stays text).

use std::collections::HashMap;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_core::actor_mark::{Mark, element};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;

use crate::grid::{CellAt, CellView};

/// The key of the column of the channel `label`.
pub(crate) const LABEL: &str = "label";

/// `words` with `mark` behind them, in one line.
pub(crate) fn beside(words: &str, text_class: &str, mark: &Mark) -> Div {
    div()
        .flex_row()
        .items_center()
        .gap(1.0)
        .child(text(words.to_owned()).class(text_class))
        .child(element(mark))
}

/// The marks of the records of an input, by row key.
pub(crate) struct Marked(HashMap<String, (String, Mark)>);

impl Marked {
    /// The marked records of `input`.
    pub(crate) fn of(input: &FormInput, ctx: &DrawCtx) -> Self {
        Self(
            input
                .rows
                .iter()
                .filter_map(|r| {
                    let label = r.get(LABEL).unwrap_or(&r.key).to_owned();
                    Mark::of(r, ctx).map(|mark| (r.key.clone(), (label, mark)))
                })
                .collect(),
        )
    }

    /// The mark of the record `row`.
    pub(crate) fn mark(&self, row: &str) -> Option<&Mark> {
        self.0.get(row).map(|(_, mark)| mark)
    }
}

impl CellView for Marked {
    fn cell(&self, at: &CellAt<'_>) -> Option<Div> {
        let (label, mark) = self.0.get(at.row).filter(|_| at.col == LABEL)?;
        Some(beside(label, "fs-grid-cell-text", mark))
    }
}

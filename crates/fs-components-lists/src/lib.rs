//! `fs-components-lists`: the lists of the widgets, cut out of `fs-components-widgets` (split1, step C).
//!
//! Listbox, list view, grid, table, tree, tree view, feed, sortable list and chip. They build on
//! `fs-components-core`; `fs-components-widgets` re-exports them under the old paths.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

// The modules reach the core by `crate::<name>` as they did inside the widgets.
use fs_components_core::{Element, icon, keys, live};
use fs_components_form::roving;

pub mod chip;
pub mod feed;
pub(crate) mod fit;
pub(crate) mod fit_priority;
pub(crate) mod fit_rules;
#[cfg(test)]
mod fit_tests;
pub mod grid;
pub mod grid_table;
pub mod list;
pub mod list_view;
pub mod listbox;
pub(crate) mod marked;
#[cfg(test)]
mod marked_tests;
pub(crate) mod measure_watch;
pub(crate) mod refused_notice;
pub mod row_table;
pub mod sortable_list;
pub mod table;
pub mod tiles;
pub mod tree;
pub mod tree_view;

#[cfg(test)]
mod grid_refresh_tests;
#[cfg(test)]
mod rows_read_props;
#[cfg(test)]
mod rows_read_tests;

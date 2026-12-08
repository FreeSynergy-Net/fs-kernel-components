//! The views of the grid.
//!
//! Pattern: none — declares the modules and re-exports.

pub(crate) mod agenda;
mod bars;
mod body;
mod grid;
mod head;
mod item_drag;
mod keys;
mod marks;
pub(crate) mod month;
mod painter;
pub(crate) mod parts;
pub(crate) mod preview;
pub(crate) mod timed;
mod toolbar;
mod week_numbers;

pub use grid::grid;
pub use keys::bind_keys;

//! The grid-table kind of the table: the spreadsheet look (the keyboard stands on a cell) as an extension of the base `table`.
//!
//! Pattern: Facade – declares and re-exports. `GridTable: Table` is the NEW name over the existing `grid` (Adapter, Strangler Fig):
//! the old `grid` view and its types stay as they are; the cell edit (`EditableTable`, the capability `Edits`) is not wired yet (card).

mod component;
pub mod form_view;
mod kind;

pub use component::GridTableComponent;
pub use kind::GridTable;

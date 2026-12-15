//! The table as a kind of the list (H-2, package W5): the trait `Table`, its entry and the widths of its columns.
//!
//! Pattern: Facade – declares and re-exports. This is the NEW kind beside the old view of this module (`super::Table`, a
//! builder of static rows): Strangler Fig, the old view stays until the new one draws the head and the widths too. The new names
//! are reached by this path (`table::kind::Table`), so the old `Table` keeps its place.

mod component;
mod mounted;
mod table;
mod width;

pub use component::TableComponent;
pub use table::{MountedTable, Table};
pub use width::{ColumnWidth, ColumnWidths};

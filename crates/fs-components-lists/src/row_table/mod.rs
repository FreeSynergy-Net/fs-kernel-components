//! The row-table kind of the table: `RowTable` (extends `Table`), the choice of columns a person makes, where it is kept and
//! the sort of a column head (CUT-table-kinds, part 1: traits, value objects and the kit; bodies follow).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. Neutral objects: no file here touches the
//! toolkit; drawing belongs to the kind.

mod column_default;
mod defaults;
pub mod fake;
mod keeper;
mod kind;
pub mod kit;
mod layout;
mod layout_text;
mod legacy_store;
mod limits;
mod place;
mod problem;
mod store;
mod stored;
mod view;

pub use column_default::ColumnDefault;
pub use defaults::ColumnDefaults;
pub use keeper::LayoutKeeper;
pub use kind::{MountedRowTable, RowTable};
pub use layout::ColumnLayout;
pub use legacy_store::FileColumnStore;
pub use limits::WidthLimits;
pub use place::Place;
pub use problem::{LayoutProblem, StoreProblem};
pub use store::{ColumnStore, MemoryStore, NoStore};
pub use stored::StoredLayout;
pub use view::RowTableView;

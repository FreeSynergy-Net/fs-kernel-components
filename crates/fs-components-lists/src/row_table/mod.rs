//! The row-table kind of the table: `RowTable` (extends `Table`), the choice of columns a person makes, where it is kept and
//! the sort of a column head (CUT-table-kinds, part 1: traits, value objects and the kit; bodies follow).
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. Neutral objects: no file here touches the
//! toolkit; drawing belongs to the kind.

mod column_default;
mod component;
mod defaults;
pub mod fake;
pub mod form_view;
mod head;
mod head_metrics;
mod keeper;
mod kind;
pub mod kit;
mod layout;
mod layout_text;
mod legacy_store;
mod limits;
mod mounted;
mod place;
mod problem;
mod state;
mod store;
mod stored;
mod styles;
mod view;
pub mod words;

pub use column_default::ColumnDefault;
pub use component::RowTableComponent;
pub use defaults::ColumnDefaults;
#[allow(deprecated)]
pub use head::sorted_words;
pub use head::{HeadParts, head_row, sorted_text};
pub use head_metrics::HeadMetrics;
pub use keeper::LayoutKeeper;
pub use kind::{MountedRowTable, RowTable};
pub use layout::ColumnLayout;
pub use legacy_store::{LegacyColumnSource, MigratingStore};
pub use limits::WidthLimits;
pub use place::Place;
pub use problem::{LayoutProblem, StoreProblem};
pub use state::RowTableState;
pub use store::{ColumnStore, MemoryStore, NoStore};
pub use stored::StoredLayout;
pub use styles::STYLES;
pub use view::RowTableView;

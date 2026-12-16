//! Sorting a table-like view by one column: the keys, the direction, the three-step cycle and the state that keeps it.
//!
//! Pattern: Facade – declares and re-exports; each file names its own pattern. Neutral (no toolkit): the component reports
//! the [`SortState`] of a column and the CALLER sorts; no file here touches rows.

mod column_key;
mod column_sort;
mod direction;
mod held;
mod lock;
mod problem;
mod state;

pub use column_key::ColumnKey;
pub use column_sort::ColumnSort;
pub use direction::SortDirection;
pub use held::Sorting;
pub use lock::order_locked;
pub use problem::SortProblem;
pub use state::SortState;

//! The style sheet of the row-table: the look of the kind, as data.
//!
//! Pattern: none – only theme variables. The row-table draws NO cell border (only the line under the head and the normal line border
//! of the table); the SELECTION is a row highlight (`--selection`) only; keyboard focus on a head shows a thin mark (`--border-focus`, 1px).
//! The grid-table keeps its own focus mark (its sheet): the cell border is style data of each kind, not code.

/// CSS of the row-table: only theme variables.
pub const STYLES: &str = r"
.fs-row-table-head-cell { display: flex; flex-direction: row; align-items: center; flex-shrink: 0; overflow: hidden; padding-left: var(--space-3); padding-right: var(--space-2); color: var(--text-secondary); font-size: var(--text-sm); font-weight: 700; }
.fs-row-table-head-cell-sortable { cursor: pointer; }
.fs-row-table-head-cell-sortable:hover { color: var(--text-primary); }
.fs-row-table-head-cell-sortable:focus { outline-width: var(--fs-focus-width); outline-color: var(--border-focus); outline-offset: var(--fs-focus-offset); }
.fs-row-table-head-cell-sortable:active { background: var(--control-pressed-bg); }
.fs-row-table-head-cell-sorted { color: var(--text-primary); }
.fs-row-table .fs-table-cell { border-width: 0px; }
.fs-row-table .fs-table-row-selected { background: var(--selection); }
.fs-row-table .fs-table-row-selected .fs-table-cell-text { color: var(--accent); }
.fs-row-table-head-cell:focus { border-width: 1px; border-color: var(--border-focus); }
.fs-row-table-edge { cursor: col-resize; }
.fs-row-table-edge:hover { background: var(--accent-subtle); }
";

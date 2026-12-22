//! The style sheet of picture-view.
//!
//! Pattern: none — only theme variables (constants, no behaviour).

/// CSS of the block: only theme variables.
pub const STYLES: &str = r"
.fs-pv { display: flex; flex-direction: column; width: 100%; height: 100%; min-height: 0; gap: var(--space-2); padding: var(--space-3); color: var(--text-primary); }
.fs-pv-title { font-size: var(--text-lg); font-weight: 600; }
.fs-pv-stage { display: flex; flex-direction: column; align-items: center; justify-content: center; flex-grow: 1; flex-basis: 0; min-width: 0; min-height: 0; overflow: hidden; }
.fs-pv-caption { color: var(--text-primary); font-size: var(--text-sm); }
.fs-pv-fact { display: flex; flex-direction: row; gap: var(--space-2); color: var(--text-secondary); font-size: var(--text-sm); }
.fs-pv-note { color: var(--text-secondary); padding: var(--space-3); }
";

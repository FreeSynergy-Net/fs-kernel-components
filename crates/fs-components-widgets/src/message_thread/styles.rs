//! The style sheet of message-thread.
//!
//! Pattern: none — only theme variables (constants, no behaviour).

/// CSS of the block: only theme variables.
pub const STYLES: &str = r"
.fs-mt { display: flex; flex-direction: column; width: 100%; height: 100%; min-height: 0; gap: var(--space-2); padding: var(--space-3); color: var(--text-primary); overflow: hidden; }
.fs-mt-day { align-self: center; color: var(--text-secondary); font-size: var(--text-sm); padding: var(--space-1) var(--space-3); }
.fs-mt-unread { display: flex; flex-direction: row; align-items: center; justify-content: center; color: var(--warning-text); font-size: var(--text-sm); border-top: 1px solid var(--warning-text); padding-top: var(--space-1); }
.fs-mt-message { display: flex; flex-direction: column; gap: var(--space-1); padding: var(--space-2) var(--space-3); border-radius: var(--radius-default); background: var(--surface-secondary); }
.fs-mt-own { align-self: flex-end; background: var(--surface-accent); }
.fs-mt-other { align-self: flex-start; }
.fs-mt-chosen { border: 1px solid var(--border-focus); }
.fs-mt-author { font-size: var(--text-sm); font-weight: 600; }
.fs-mt-body { display: flex; flex-direction: column; gap: var(--space-1); }
.fs-mt-quote { color: var(--text-secondary); font-size: var(--text-sm); border-left: 2px solid var(--border-default); padding-left: var(--space-2); }
.fs-mt-reactions { display: flex; flex-direction: row; flex-wrap: wrap; gap: var(--space-1); }
.fs-mt-reaction { display: flex; flex-direction: row; gap: var(--space-1); padding: 0 var(--space-2); border-radius: var(--radius-default); background: var(--surface-tertiary); font-size: var(--text-sm); }
.fs-mt-actions { display: flex; flex-direction: row; gap: var(--space-2); }
.fs-mt-action, .fs-mt-more { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-mt-delivery { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-mt-delivery-failed { color: var(--error-text); }
.fs-mt-picture { display: flex; flex-direction: column; align-items: flex-start; }
.fs-mt-note { color: var(--text-secondary); padding: var(--space-3); }
";

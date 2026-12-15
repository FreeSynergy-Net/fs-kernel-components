//! What a button of the toolbar does.
//!
//! Pattern: Command – a closed set of the things a toolbar button can ask; the host carries each out in one place.

use fs_components_canvas::ToolName;

/// Pattern: Command – a press on a toolbar button.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// Make this tool the active one.
    Use(ToolName),
    /// One zoom step in.
    ZoomIn,
    /// One zoom step out.
    ZoomOut,
    /// Show every item whole.
    Fit,
}

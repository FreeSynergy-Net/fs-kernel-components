//! What a tool is told besides the event.
//!
//! Pattern: Parameter Object – the slots to make commands with, the limits, and what is selected now.

use fs_components_form::component::ItemKey;

use crate::{CanvasLimits, Slots};

/// Pattern: Parameter Object – the facts a tool needs, handed by the canvas with every event.
pub struct ToolContext<'a> {
    /// Makes the commands.
    pub slots: &'a Slots,
    /// The limits (drag threshold, note size, link kind).
    pub limits: &'a CanvasLimits,
    /// The items selected now.
    pub selected: &'a [ItemKey],
}

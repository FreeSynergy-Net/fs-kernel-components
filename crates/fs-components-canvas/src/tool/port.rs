//! The port of a tool.
//!
//! Pattern: Strategy – one trait, one object per kind. A tool is told an event and answers with commands; it never changes
//! items (the commands go through the canvas to the owner, who decides).

use super::{Overlay, Pointer, ToolContext, ToolIdentity};
use crate::{CanvasCommand, IconName, ToolName};

/// A kind of tool.
pub trait Tool: Send + Sync {
    /// Name and icon name.
    fn identity(&self) -> &ToolIdentity;

    /// The name (`tool.select`).
    fn name(&self) -> &ToolName {
        self.identity().name()
    }

    /// The freedesktop icon name.
    fn icon(&self) -> &IconName {
        self.identity().icon()
    }

    /// An event in world coordinates; the commands it makes. A gesture that is not finished answers nothing.
    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand>;

    /// What the host draws while a gesture runs.
    fn overlay(&self) -> Overlay;

    /// Drop a gesture under way (another tool was chosen, or the owner refused).
    fn cancel(&self);
}

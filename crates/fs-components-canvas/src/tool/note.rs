//! The note tool.
//!
//! Pattern: Strategy (a kind of `Tool`) – a press makes the command "new note here"; the module creates the value and answers
//! with its key, the canvas creates nothing.

use fs_components_form::view2d::Point;

use super::{Overlay, Phase, Pointer, Tool, ToolContext, ToolIdentity};
use crate::{CanvasCommand, Layer, Payload, Placement, slot};

/// The tool `tool.note`.
pub struct NoteTool {
    identity: ToolIdentity,
}

impl NoteTool {
    /// The default, from `data/tools.toml`.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            identity: ToolIdentity::standard("note"),
        }
    }
}

impl Tool for NoteTool {
    fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
        if event.phase != Phase::Down {
            return Vec::new();
        }
        let (width, height) = context.limits.note_size();
        let at: Point = event.at;
        let place = Placement::new(at, width, height, Layer::default());
        context
            .slots
            .command(slot::NOTE, Payload::Note(place))
            .into_iter()
            .collect()
    }

    fn overlay(&self) -> Overlay {
        Overlay::None
    }

    fn cancel(&self) {}
}

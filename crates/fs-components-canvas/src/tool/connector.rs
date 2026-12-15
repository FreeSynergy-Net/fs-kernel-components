//! The connector tool.
//!
//! Pattern: Strategy (a kind of `Tool`) – press on item A, release on item B: the command `connect` (A, B). A release on
//! nothing or on A makes no command.

use std::sync::Mutex;

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::Point;

use super::{Overlay, Phase, Pointer, Tool, ToolContext, ToolIdentity};
use crate::lock::lock;
use crate::{CanvasCommand, Hit, Payload, slot};

/// A line from an item to the pointer.
struct Drawing {
    from: ItemKey,
    to: Point,
}

/// The tool `tool.connector`.
pub struct ConnectorTool {
    identity: ToolIdentity,
    drawing: Mutex<Option<Drawing>>,
}

impl ConnectorTool {
    /// The default, from `data/tools.toml`.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            identity: ToolIdentity::standard("connector"),
            drawing: Mutex::new(None),
        }
    }
}

impl Tool for ConnectorTool {
    fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
        let mut drawing = lock(&self.drawing);
        match event.phase {
            Phase::Down => {
                *drawing = match &event.under {
                    Hit::Item(item) | Hit::Handle(item) => Some(Drawing {
                        from: item.clone(),
                        to: event.at,
                    }),
                    _ => None,
                };
                Vec::new()
            }
            Phase::Drag => {
                if let Some(line) = drawing.as_mut() {
                    line.to = event.at;
                }
                Vec::new()
            }
            Phase::Up => {
                let Some(line) = drawing.take() else {
                    return Vec::new();
                };
                match &event.under {
                    Hit::Item(to) | Hit::Handle(to) if *to != line.from => context
                        .slots
                        .command(
                            slot::CONNECT,
                            Payload::Connect {
                                from: line.from,
                                to: to.clone(),
                            },
                        )
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                }
            }
        }
    }

    fn overlay(&self) -> Overlay {
        lock(&self.drawing)
            .as_ref()
            .map_or(Overlay::None, |line| Overlay::Line {
                from: line.from.clone(),
                to: line.to,
            })
    }

    fn cancel(&self) {
        *lock(&self.drawing) = None;
    }
}

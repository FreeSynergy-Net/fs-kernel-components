//! The connector tool.
//!
//! Pattern: Strategy (a kind of `Tool`) – press on item A, release on item B: the command `connect` (A, B) with the anchors the
//! two presses mean (the middle of an item = auto, near one of its eight points = fixed there). A release on nothing or on A
//! makes no command. While the line is dragged the overlay says the preview: the item the pointer is over and the anchor a
//! drop there would give.

use std::sync::Mutex;

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::Point;

use super::{Overlay, Phase, Pointer, Tool, ToolContext, ToolIdentity};
use crate::lock::lock;
use crate::{Anchor, CanvasCommand, Ends, Hit, Payload, slot};

/// A line from an item to the pointer.
struct Drawing {
    from: ItemKey,
    from_anchor: Anchor,
    to: Point,
    over: Option<(ItemKey, Anchor)>,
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

/// The item under the pointer and the anchor a drop at the pointer means on it.
fn anchored(event: &Pointer, context: &ToolContext<'_>) -> Option<(ItemKey, Anchor)> {
    let (Hit::Item(item) | Hit::Handle(item)) = &event.under else {
        return None;
    };
    let bounds = context.items.placement(item)?.bounds();
    Some((
        item.clone(),
        context
            .anchors
            .drop_on(&bounds, event.at, context.anchor_reach),
    ))
}

impl Tool for ConnectorTool {
    fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
        let mut drawing = lock(&self.drawing);
        match event.phase {
            Phase::Down => {
                *drawing = anchored(event, context).map(|(from, from_anchor)| Drawing {
                    from,
                    from_anchor,
                    to: event.at,
                    over: None,
                });
                Vec::new()
            }
            Phase::Drag => {
                if let Some(line) = drawing.as_mut() {
                    line.to = event.at;
                    line.over = anchored(event, context).filter(|(item, _)| *item != line.from);
                }
                Vec::new()
            }
            Phase::Up => {
                let Some(line) = drawing.take() else {
                    return Vec::new();
                };
                match anchored(event, context) {
                    Some((to, to_anchor)) if to != line.from => context
                        .slots
                        .command(
                            slot::CONNECT,
                            Payload::Connect {
                                from: line.from,
                                to,
                                ends: Ends {
                                    from: line.from_anchor,
                                    to: to_anchor,
                                },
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
            .map_or(Overlay::None, |line| Overlay::Link {
                from: line.from.clone(),
                from_anchor: line.from_anchor,
                to: line.to,
                over: line.over.clone(),
            })
    }

    fn cancel(&self) {
        *lock(&self.drawing) = None;
    }
}

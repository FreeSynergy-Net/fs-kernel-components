//! The select tool.
//!
//! Pattern: Strategy (a kind of `Tool`) – pick, move, resize and rubber-band; a press on empty space with the middle button
//! pans. It makes commands only: `select`, `move` / `move-many`, `resize`, `view`.

use std::sync::Mutex;

use fs_components_form::component::ItemKey;
use fs_components_form::view2d::Bounds;

use super::gesture::{Gesture, apart, step};
use super::{Button, Overlay, Phase, Pointer, Tool, ToolContext, ToolIdentity};
use crate::lock::lock;
use crate::{CanvasCommand, Hit, Payload, Target, slot};

/// The tool `tool.select`.
pub struct SelectTool {
    identity: ToolIdentity,
    gesture: Mutex<Gesture>,
}

impl SelectTool {
    /// The default, from `data/tools.toml`.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            identity: ToolIdentity::standard("select"),
            gesture: Mutex::new(Gesture::Idle),
        }
    }
}

fn make(context: &ToolContext<'_>, word: &str, payload: Payload) -> Vec<CanvasCommand> {
    context.slots.command(word, payload).into_iter().collect()
}

fn pick(context: &ToolContext<'_>, targets: Vec<Target>) -> Vec<CanvasCommand> {
    make(context, slot::SELECT, Payload::Pick(targets))
}

/// A press: what it picks and which gesture it begins.
fn down(event: &Pointer, context: &ToolContext<'_>) -> (Gesture, Vec<CanvasCommand>) {
    let begin = |item: &ItemKey| {
        let carried = if context.selected.contains(item) {
            context.selected.to_vec()
        } else {
            vec![item.clone()]
        };
        (carried, !context.selected.contains(item))
    };
    if event.button == Button::Middle {
        return (Gesture::Panning { anchor: event.at }, Vec::new());
    }
    match &event.under {
        Hit::Item(item) => {
            let (items, picks) = begin(item);
            let commands = if picks {
                pick(context, vec![Target::Item(item.clone())])
            } else {
                Vec::new()
            };
            let moving = Gesture::Moving {
                items,
                from: event.at,
                to: event.at,
                start: event.pixel,
                now: event.pixel,
            };
            (moving, commands)
        }
        Hit::Handle(item) => {
            let resizing = Gesture::Resizing {
                item: item.clone(),
                from: event.at,
                to: event.at,
                start: event.pixel,
                now: event.pixel,
            };
            (resizing, pick(context, vec![Target::Item(item.clone())]))
        }
        Hit::Connector(edge) => (
            Gesture::Idle,
            pick(context, vec![Target::Connector(edge.clone())]),
        ),
        Hit::Nothing => (
            Gesture::Banding {
                from: event.at,
                to: event.at,
                start: event.pixel,
                now: event.pixel,
            },
            Vec::new(),
        ),
    }
}

/// A release: the command the gesture ends in.
fn up(gesture: Gesture, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
    let far = |a, b| apart(a, b, context.limits.drag());
    match gesture {
        Gesture::Moving {
            items,
            from,
            to,
            start,
            now,
        } if far(start, now) => {
            let word = if items.len() > 1 {
                slot::MOVE_MANY
            } else {
                slot::MOVE
            };
            make(
                context,
                word,
                Payload::Move {
                    items,
                    by: step(from, to),
                },
            )
        }
        Gesture::Resizing {
            item,
            from,
            to,
            start,
            now,
        } if far(start, now) => make(
            context,
            slot::RESIZE,
            Payload::Resize {
                item,
                by: step(from, to),
            },
        ),
        Gesture::Banding {
            from,
            to,
            start,
            now,
        } => {
            if far(start, now) {
                make(
                    context,
                    slot::SELECT,
                    Payload::Within(Bounds::between(from, to)),
                )
            } else {
                pick(context, Vec::new())
            }
        }
        _ => Vec::new(),
    }
}

/// A drag: the gesture moves on; panning answers at once.
fn drag(gesture: &mut Gesture, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
    match gesture {
        Gesture::Moving { to, now, .. }
        | Gesture::Resizing { to, now, .. }
        | Gesture::Banding { to, now, .. } => {
            *to = event.at;
            *now = event.pixel;
            Vec::new()
        }
        Gesture::Panning { anchor } => {
            make(context, slot::VIEW, Payload::Pan(step(event.at, *anchor)))
        }
        Gesture::Idle => Vec::new(),
    }
}

impl Tool for SelectTool {
    fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
        let mut gesture = lock(&self.gesture);
        match event.phase {
            Phase::Down => {
                let (next, commands) = down(event, context);
                *gesture = next;
                commands
            }
            Phase::Drag => drag(&mut gesture, event, context),
            Phase::Up => {
                let ended = std::mem::replace(&mut *gesture, Gesture::Idle);
                // the last position counts: the release is the final drag
                let mut ended = ended;
                let _last = drag(&mut ended, event, context);
                up(ended, context)
            }
        }
    }

    fn overlay(&self) -> Overlay {
        match &*lock(&self.gesture) {
            Gesture::Moving { from, to, .. } => Overlay::Dragging(step(*from, *to)),
            Gesture::Resizing { from, to, .. } => Overlay::Resizing(step(*from, *to)),
            Gesture::Banding { from, to, .. } => Overlay::Band(Bounds::between(*from, *to)),
            Gesture::Panning { .. } | Gesture::Idle => Overlay::None,
        }
    }

    fn cancel(&self) {
        *lock(&self.gesture) = Gesture::Idle;
    }
}

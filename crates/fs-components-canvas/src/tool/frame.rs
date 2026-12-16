//! The frame tool.
//!
//! Pattern: Strategy (a kind of `Tool`) – press = start point, drag = rubber band in the overlay, release = ONE command `create`
//! carrying the frame (kind, rule, start, end). One implementation serves every kind the owner declares; the canvas makes no
//! shape, the owner decides (`Told`). A click without a drag makes nothing.

use std::sync::Mutex;

use fs_components_form::view2d::{Pixel, Point};

use super::gesture::apart;
use super::{Button, Overlay, Phase, Pointer, Tool, ToolContext, ToolIdentity};
use crate::lock::lock;
use crate::{CanvasCommand, Frame, FrameKindDecl, Payload, slot};

/// A press that may become a frame.
struct Drawing {
    start: Point,
    now: Point,
    pressed: Pixel,
    dragged: bool,
}

/// The tool `tool.frame.<kind>`.
pub struct FrameTool {
    identity: ToolIdentity,
    decl: FrameKindDecl,
    drawing: Mutex<Option<Drawing>>,
}

impl FrameTool {
    /// The tool of a kind the owner declares.
    #[must_use]
    pub fn new(decl: FrameKindDecl) -> Self {
        Self {
            identity: ToolIdentity::frame(decl.kind()),
            decl,
            drawing: Mutex::new(None),
        }
    }

    fn frame(&self, drawing: &Drawing) -> Frame {
        Frame::new(
            self.decl.rule(),
            self.decl.kind().clone(),
            drawing.start,
            drawing.now,
        )
    }
}

impl Tool for FrameTool {
    fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    fn pointer(&self, event: &Pointer, context: &ToolContext<'_>) -> Vec<CanvasCommand> {
        let mut drawing = lock(&self.drawing);
        match event.phase {
            Phase::Down => {
                *drawing = (event.button == Button::Primary).then_some(Drawing {
                    start: event.at,
                    now: event.at,
                    pressed: event.pixel,
                    dragged: false,
                });
                Vec::new()
            }
            Phase::Drag => {
                if let Some(line) = drawing.as_mut() {
                    line.now = event.at;
                    line.dragged |= apart(line.pressed, event.pixel, context.limits.drag());
                }
                Vec::new()
            }
            Phase::Up => {
                let Some(mut done) = drawing.take() else {
                    return Vec::new();
                };
                done.now = event.at;
                if !(done.dragged || apart(done.pressed, event.pixel, context.limits.drag())) {
                    return Vec::new();
                }
                context
                    .slots
                    .command(slot::CREATE, Payload::Frame(self.frame(&done)))
                    .into_iter()
                    .collect()
            }
        }
    }

    fn overlay(&self) -> Overlay {
        lock(&self.drawing)
            .as_ref()
            .filter(|drawing| drawing.dragged)
            .map_or(Overlay::None, |drawing| Overlay::Frame(self.frame(drawing)))
    }

    fn cancel(&self) {
        *lock(&self.drawing) = None;
    }
}

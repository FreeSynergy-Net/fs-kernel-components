//! What a canvas answers to the pointer and the keys.
//!
//! Pattern: Facade over the toolbox – the canvas finds what lies under the pointer, tells the active tool, and hands back its
//! commands; it carries none out.

use std::sync::Arc;

use fs_components_form::capability::{Told, Viewport};
use fs_components_form::view2d::{Pixel, Span};

use super::{Canvas, Direction};
use crate::lock::lock;
use crate::tool::{Button, Phase, Pointer, ToolContext};
use crate::{CanvasCommand, Payload, slot};

impl Canvas {
    /// A pointer event at the screen place `pixel`: the active tool answers with commands. The commands are not carried out;
    /// tell each to [`Canvas::tell`]. A canvas that may not be written (`readonly`, `disabled`, `busy`) answers nothing.
    #[must_use]
    pub fn pointer(&self, phase: Phase, button: Button, pixel: Pixel) -> Vec<CanvasCommand> {
        let Some(tool) = self.toolbox.active() else {
            return Vec::new();
        };
        if !matches!(self.states.writable(), Told::Yes(_)) {
            return Vec::new();
        }
        let view = self.view();
        let at = Arc::clone(&lock(&self.projection)).world_at(&view, pixel);
        let event = Pointer {
            phase,
            button,
            at,
            pixel,
            under: self.hit(at, &view),
        };
        let selected = self.chosen.items();
        let context = ToolContext {
            slots: &self.slots,
            limits: &self.limits,
            selected: &selected,
            items: &self.items,
            anchors: &self.anchors,
            anchor_reach: Span::new(self.anchors.reach().get() / view.scale().get())
                .unwrap_or_else(|_| self.anchors.reach()),
        };
        tool.pointer(&event, &context)
    }

    /// An arrow key: the command that moves the selection by one step from data (none when no item is selected).
    #[must_use]
    pub fn nudge(&self, way: Direction) -> Vec<CanvasCommand> {
        let items = self.chosen.items();
        let word = if items.len() > 1 {
            slot::MOVE_MANY
        } else {
            slot::MOVE
        };
        if items.is_empty() {
            return Vec::new();
        }
        let by = way.by(self.limits.step());
        self.slots
            .command(word, Payload::Move { items, by })
            .into_iter()
            .collect()
    }

    /// Show every item whole (`NotYet` when the limits stop it short or there is no item).
    pub fn fit_all(&self) -> Told {
        let projection = Arc::clone(&lock(&self.projection));
        let corners: Vec<_> = self
            .items
            .corners()
            .into_iter()
            .map(|corner| projection.to_plane(corner))
            .collect();
        self.fit(&corners)
    }
}

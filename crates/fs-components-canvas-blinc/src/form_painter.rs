//! The canvas of a form on Blinc.
//!
//! Pattern: Adapter – the `CanvasPainter` port of `fs-components-canvas` over the Blinc widget; the faces of the items come from
//! the latest read of the form (`SharedReading`), the canvas model is the one the form binding made.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_canvas::{Canvas, CanvasPainter, FormItem, FrameRule, SharedReading};
use fs_components_fields::Look;
use fs_components_form::component::{ItemKey, Room};
use fs_components_form::form_view::DrawCtx;

use crate::{CanvasSource, CanvasWidget, Face, Reading};

/// Pattern: Adapter – what the widget reads from the form of the canvas.
pub(crate) struct FormSource(SharedReading);

impl FormSource {
    /// The source over the shared reading.
    pub(crate) fn of(reading: SharedReading) -> Self {
        Self(reading)
    }
}

impl FormSource {
    fn face_of(&self, item: &FormItem) -> Face {
        let Some(shape) = item.shape() else {
            let card = Face::card(item.label());
            return item
                .body()
                .map_or(card.clone(), |body| card.with_body(body));
        };
        let rule = self
            .0
            .get()
            .kinds()
            .iter()
            .find(|decl| decl.kind() == shape)
            .map(fs_components_canvas::FrameKindDecl::rule);
        match rule {
            Some(FrameRule::Segment) => Face::segment(item.rising()),
            _ => Face::outline(),
        }
    }
}

impl CanvasSource for FormSource {
    fn read(&self) -> Reading {
        let reading = self.0.get();
        Reading {
            items: reading.placed(),
            edges: reading.edges().to_vec(),
            ends: reading.ends().to_vec(),
        }
    }

    fn face(&self, item: &ItemKey) -> Face {
        self.0
            .get()
            .items()
            .iter()
            .find(|shown| shown.key() == item)
            .map_or_else(|| Face::card("?"), |shown| self.face_of(shown))
    }
}

/// Pattern: Adapter – the Blinc painter of a form-bound canvas.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlincPainter;

impl CanvasPainter for BlincPainter {
    fn paint(
        &self,
        canvas: &Arc<Canvas>,
        shown: &SharedReading,
        draw: &DrawCtx,
        room: Room,
    ) -> Div {
        let look = Look::new(draw.look.0, draw.look.1);
        let widget = CanvasWidget::new(
            Arc::clone(canvas),
            Arc::new(FormSource(shown.clone())),
            look,
        );
        div().child(widget.build(room.width, room.height))
    }
}

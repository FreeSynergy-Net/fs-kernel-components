//! The painter that keeps its widget.
//!
//! Pattern: Adapter (the `CanvasPainter` port over the Blinc widget) + Memo – the widget is made on the first drawing and reused
//! while the look stays, so a rebuild of the page draws the same widget (its live area, its steps) and a picture can take it.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_canvas::{Canvas, CanvasPainter, SharedReading};
use fs_components_fields::Look;
use fs_components_form::component::Room;
use fs_components_form::form_view::DrawCtx;
use fs_components_styles::StyleId;

use crate::CanvasWidget;
use crate::form_painter::FormSource;

/// Pattern: Memo – the widget with the look it was made for.
type Held = Option<((StyleId, bool), Arc<CanvasWidget>)>;

/// Pattern: Adapter + Memo – the Blinc painter of a form-bound canvas that keeps its widget.
#[derive(Default)]
pub struct KeptPainter {
    held: Mutex<Held>,
}

impl KeptPainter {
    /// The widget of the last drawing, if there was one.
    #[must_use]
    pub fn widget(&self) -> Option<Arc<CanvasWidget>> {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|(_, widget)| Arc::clone(widget))
    }

    fn widget_for(
        &self,
        canvas: &Arc<Canvas>,
        shown: &SharedReading,
        draw: &DrawCtx,
    ) -> Arc<CanvasWidget> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((look, widget)) = held.as_ref()
            && *look == draw.look
        {
            return Arc::clone(widget);
        }
        let widget = Arc::new(CanvasWidget::new(
            Arc::clone(canvas),
            Arc::new(FormSource::of(shown.clone())),
            Look::new(draw.look.0, draw.look.1),
        ));
        *held = Some((draw.look, Arc::clone(&widget)));
        widget
    }
}

impl CanvasPainter for KeptPainter {
    fn paint(
        &self,
        canvas: &Arc<Canvas>,
        shown: &SharedReading,
        draw: &DrawCtx,
        room: Room,
    ) -> Div {
        let widget = self.widget_for(canvas, shown, draw);
        div().child(widget.build(room.width, room.height))
    }
}

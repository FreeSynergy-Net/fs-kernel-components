//! What puts a canvas on the screen.
//!
//! Pattern: Port (Strategy) – the toolkit adapter (the Blinc widget, a layer above) draws the canvas model and the latest read of
//! the form; the binding knows the model and the form, never a toolkit widget.

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_form::component::Room;
use fs_components_form::form_view::DrawCtx;

use crate::{Canvas, SharedReading};

/// Pattern: Port – draws one canvas in one room.
pub trait CanvasPainter: Send + Sync {
    /// The elements of `canvas` for `room`; `shown` holds what the form says now (faces of the items).
    fn paint(&self, canvas: &Arc<Canvas>, shown: &SharedReading, draw: &DrawCtx, room: Room)
    -> Div;
}

//! The backdrop: what the canvas says to draw behind the items.
//!
//! Pattern: View function – the plan of the backdrop (lines) in the colour of the style; a picture behind the items is a card
//! (the picture names need the picture store of the pictures component).

use blinc_layout::div::Div;
use fs_components_canvas::Canvas;
use fs_components_fields::Look;
use fs_components_form::backdrop::Drawn;

use crate::look::DrawLook;
use crate::rect::Spot;
use crate::shapes::{Shape, layer};

/// The grid (or nothing) of `canvas`, `width` x `height`.
pub(crate) fn backdrop(
    canvas: &Canvas,
    look: &Look,
    draw: &DrawLook,
    width: f32,
    height: f32,
) -> Div {
    let (line_width, opacity) = draw.grid();
    let color = Look::color(look.palette().border).with_alpha(opacity);
    let shapes = match canvas.backdrop_plan() {
        Drawn::Lines(lines) => lines
            .into_iter()
            .map(|line| Shape::Line {
                from: Spot::of(line.from),
                to: Spot::of(line.to),
                width: line_width,
                color,
            })
            .collect(),
        _ => Vec::new(),
    };
    layer(shapes, width, height)
}

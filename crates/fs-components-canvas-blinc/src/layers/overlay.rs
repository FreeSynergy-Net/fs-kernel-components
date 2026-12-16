//! What the active tool shows while a gesture runs.
//!
//! Pattern: View function – the overlay of the model (band, frame, dragging, resizing, line) as shapes in the accent of the style; the
//! model decides what is shown, this decides how.

use blinc_layout::div::Div;
use fs_components_canvas::FrameRule;
use fs_components_canvas::tool::Overlay;
use fs_components_canvas::{Canvas, Target};
use fs_components_fields::Look;
use fs_components_form::view2d::Offset;

use crate::look::DrawLook;
use crate::rect::{ScreenRect, Spot};
use crate::shapes::{Shape, layer};

/// The shadows of the selected items as they would be after `shift`.
fn shadows(canvas: &Canvas, shift: Offset, grow: bool, look: &Look, draw: &DrawLook) -> Vec<Shape> {
    let color = Look::color(look.palette().accent_text);
    canvas
        .selected()
        .into_iter()
        .filter_map(|target| match target {
            Target::Item(item) => canvas.items().placement(&item),
            _ => None,
        })
        .filter_map(|placement| {
            if grow {
                placement.resized(shift)
            } else {
                Some(placement.moved(shift))
            }
        })
        .map(|placement| Shape::Frame {
            rect: ScreenRect::of(canvas, &placement.bounds()),
            fill: Some(color.with_alpha(draw.ghost())),
            edge: Some((draw.ghost_width(), color)),
        })
        .collect()
}

fn shapes_of(canvas: &Canvas, look: &Look, draw: &DrawLook) -> Vec<Shape> {
    let accent = Look::color(look.palette().accent_text);
    match canvas.overlay() {
        Overlay::Band(bounds) => vec![Shape::Frame {
            rect: ScreenRect::of(canvas, &bounds),
            fill: Some(accent.with_alpha(draw.band())),
            edge: Some((draw.ghost_width(), accent)),
        }],
        Overlay::Frame(frame) => vec![match frame.rule() {
            FrameRule::Segment => Shape::Line {
                from: Spot::world(canvas, frame.start()),
                to: Spot::world(canvas, frame.end()),
                width: draw.ghost_width(),
                color: accent,
            },
            _ => Shape::Frame {
                rect: ScreenRect::of(canvas, &frame.bounds()),
                fill: Some(accent.with_alpha(draw.band())),
                edge: Some((draw.ghost_width(), accent)),
            },
        }],
        Overlay::Dragging(shift) => shadows(canvas, shift, false, look, draw),
        Overlay::Resizing(shift) => shadows(canvas, shift, true, look, draw),
        Overlay::Line { from, to } => canvas
            .items()
            .placement(&from)
            .map(|p| {
                let start = ScreenRect::of(canvas, &p.bounds()).middle();
                vec![Shape::Line {
                    from: start,
                    to: Spot::world(canvas, to),
                    width: draw.ghost_width(),
                    color: accent,
                }]
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// The overlay of `canvas`, `width` x `height`.
pub(crate) fn overlay(
    canvas: &Canvas,
    look: &Look,
    draw: &DrawLook,
    width: f32,
    height: f32,
) -> Div {
    layer(shapes_of(canvas, look, draw), width, height)
}

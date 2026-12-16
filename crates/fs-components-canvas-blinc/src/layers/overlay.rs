//! What the active tool shows while a gesture runs.
//!
//! Pattern: View function – the overlay of the model (band, frame, dragging, resizing, line) as shapes in the accent of the style; the
//! model decides what is shown, this decides how.

use blinc_layout::div::Div;
use fs_components_canvas::tool::Overlay;
use fs_components_canvas::{Anchor, AnchorPoint, Ends, FrameRule};
use fs_components_canvas::{Canvas, Target};
use fs_components_fields::Look;
use fs_components_form::component::ItemKey;
use fs_components_form::view2d::{Offset, Point};

use super::drawn;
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

/// The eight anchor handles of an item, the one a drop would fix the end at in the active size.
fn handles(
    canvas: &Canvas,
    item: &ItemKey,
    active: Anchor,
    look: &Look,
    draw: &DrawLook,
) -> Vec<Shape> {
    let Some(place) = canvas.items().placement(item) else {
        return Vec::new();
    };
    let color = Look::color(look.palette().accent_text);
    let (side, big) = draw.anchor();
    let bounds = place.bounds();
    AnchorPoint::ALL
        .iter()
        .map(|point| {
            let at = Spot::world(canvas, point.at(&bounds));
            let chosen = active == Anchor::Fixed(*point);
            let s = if chosen { big } else { side };
            Shape::Frame {
                rect: ScreenRect {
                    x: at.x - s / 2.0,
                    y: at.y - s / 2.0,
                    w: s,
                    h: s,
                },
                fill: chosen.then_some(color),
                edge: Some((draw.ghost_width(), color)),
            }
        })
        .collect()
}

/// A connector being dragged: the handles of the start item and of the item the pointer is over, and the line: to the snap
/// point of the anchor a drop would give (the preview), or to the pointer.
fn link_preview(
    canvas: &Canvas,
    from: &ItemKey,
    from_anchor: Anchor,
    to: Point,
    over: Option<(ItemKey, Anchor)>,
    look: &Look,
    draw: &DrawLook,
) -> Vec<Shape> {
    let accent = Look::color(look.palette().accent_text);
    let mut shapes = handles(canvas, from, from_anchor, look, draw);
    match over {
        Some((item, anchor)) => {
            shapes.extend(handles(canvas, &item, anchor, look, draw));
            let ends = Ends {
                from: from_anchor,
                to: anchor,
            };
            if let Some(course) = canvas.course_between(from, &item, ends) {
                shapes.extend(drawn(canvas, &course, draw.ghost_width(), accent, draw));
            }
        }
        None => {
            if let Some(place) = canvas.items().placement(from) {
                let rect = ScreenRect::of(canvas, &place.bounds());
                let target = Spot::world(canvas, to);
                let start = match from_anchor {
                    Anchor::Fixed(point) => Spot::world(canvas, point.at(&place.bounds())),
                    Anchor::Auto => rect.edge_towards(target),
                };
                shapes.push(Shape::Line {
                    from: start,
                    to: target,
                    width: draw.ghost_width(),
                    color: accent,
                });
            }
        }
    }
    shapes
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
        Overlay::Link {
            from,
            from_anchor,
            to,
            over,
        } => link_preview(canvas, &from, from_anchor, to, over, look, draw),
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

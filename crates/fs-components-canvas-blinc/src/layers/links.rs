//! The connectors between the items.
//!
//! Pattern: View function – the course the canvas worked out (straight or curved, by the style of the canvas) from the border of
//! one item to the border of the other, with an arrow head at the end that follows the end tangent; a selected connector is
//! thicker in the accent; an end held at a fixed anchor shows a dot. Drawn in the `edges` band, so a line lies over the notes and
//! under the cards.

use blinc_layout::div::Div;
use fs_components_canvas::{Anchor, Canvas, Course, Target};
use fs_components_fields::Look;
use fs_components_form::capability::{Edge, Links};

use crate::look::DrawLook;
use crate::rect::{ScreenRect, Spot};
use crate::shapes::{Shape, layer};

/// The course in the pixels of the screen.
pub(crate) fn path_of(canvas: &Canvas, course: &Course) -> Vec<Spot> {
    course
        .points()
        .iter()
        .map(|p| Spot::world(canvas, *p))
        .collect()
}

/// The path and the arrow head of `course`, in `color`.
pub(crate) fn drawn(
    canvas: &Canvas,
    course: &Course,
    width: f32,
    color: blinc_core::Color,
    draw: &DrawLook,
) -> Vec<Shape> {
    let points = path_of(canvas, course);
    let (length, half) = draw.head();
    let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
        return Vec::new();
    };
    let _ = first;
    vec![
        Shape::Path {
            points,
            width,
            color,
        },
        Shape::Head {
            tip: last,
            from: Spot::world(canvas, course.heading()),
            length,
            half,
            color,
        },
    ]
}

fn dot(at: Spot, side: f32, color: blinc_core::Color) -> Shape {
    Shape::Frame {
        rect: ScreenRect {
            x: at.x - side / 2.0,
            y: at.y - side / 2.0,
            w: side,
            h: side,
        },
        fill: Some(color),
        edge: None,
    }
}

fn shapes_of(
    canvas: &Canvas,
    edge: &Edge,
    selected: bool,
    look: &Look,
    draw: &DrawLook,
) -> Vec<Shape> {
    let Some(course) = canvas.course_of(edge) else {
        return Vec::new();
    };
    let palette = look.palette();
    let color = Look::color(if selected {
        palette.accent_text
    } else {
        palette.text_weak
    });
    let mut shapes = drawn(canvas, &course, draw.link(selected), color, draw);
    let ends = canvas.ends_of(edge);
    let (side, _) = draw.anchor();
    if ends.from != Anchor::Auto {
        shapes.push(dot(Spot::world(canvas, course.start()), side, color));
    }
    if ends.to != Anchor::Auto {
        shapes.push(dot(Spot::world(canvas, course.end()), side, color));
    }
    shapes
}

/// The connectors of `canvas`, `width` x `height`.
pub(crate) fn links(canvas: &Canvas, look: &Look, draw: &DrawLook, width: f32, height: f32) -> Div {
    let selected = canvas.selected();
    let shapes = canvas
        .edges()
        .all()
        .iter()
        .flat_map(|edge| {
            let chosen = selected.contains(&Target::Connector(edge.clone()));
            shapes_of(canvas, edge, chosen, look, draw)
        })
        .collect();
    layer(shapes, width, height)
}

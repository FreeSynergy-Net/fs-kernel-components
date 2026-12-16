//! What a layer draws, as a list.
//!
//! Pattern: Command list (display list) – the layers (backdrop, connectors, overlay) only SAY what to draw; the one painter here
//! turns the list into Blinc calls on one canvas element. The list holds colours the style gave, never one of its own.

use blinc_core::{Brush, Color, DrawContext, Path, Stroke};
use blinc_layout::canvas::canvas;
use blinc_layout::div::{Div, div};

use crate::rect::{ScreenRect, Spot};

/// One thing to draw.
#[derive(Clone, Debug)]
pub(crate) enum Shape {
    /// A straight line.
    Line {
        from: Spot,
        to: Spot,
        width: f32,
        color: Color,
    },
    /// A path through several points (a curve already cut into short pieces).
    Path {
        points: Vec<Spot>,
        width: f32,
        color: Color,
    },
    /// A box, filled, outlined, or both.
    Frame {
        rect: ScreenRect,
        fill: Option<Color>,
        edge: Option<(f32, Color)>,
    },
    /// A filled arrow head with its tip at `tip`, pointing away from `from`.
    Head {
        tip: Spot,
        from: Spot,
        length: f32,
        half: f32,
        color: Color,
    },
}

fn open(points: &[Spot]) -> Path {
    let mut points = points.iter();
    let Some(first) = points.next() else {
        return Path::new();
    };
    points.fold(Path::new().move_to(first.x, first.y), |path, at| {
        path.line_to(at.x, at.y)
    })
}

fn corners(rect: &ScreenRect) -> [Spot; 4] {
    let far = rect.far();
    [
        Spot {
            x: rect.x,
            y: rect.y,
        },
        Spot {
            x: far.x,
            y: rect.y,
        },
        far,
        Spot {
            x: rect.x,
            y: far.y,
        },
    ]
}

/// The two back corners of an arrow head.
fn wings(tip: Spot, from: Spot, length: f32, half: f32) -> [Spot; 2] {
    let (dx, dy) = (tip.x - from.x, tip.y - from.y);
    let size = dx.hypot(dy).max(f32::EPSILON);
    let (ux, uy) = (dx / size, dy / size);
    let back = Spot {
        x: tip.x - ux * length,
        y: tip.y - uy * length,
    };
    [
        Spot {
            x: back.x - uy * half,
            y: back.y + ux * half,
        },
        Spot {
            x: back.x + uy * half,
            y: back.y - ux * half,
        },
    ]
}

fn paint(ctx: &mut dyn DrawContext, shapes: &[Shape]) {
    for shape in shapes {
        match shape {
            Shape::Line {
                from,
                to,
                width,
                color,
            } => ctx.stroke_path(
                &open(&[*from, *to]),
                &Stroke::new(*width),
                Brush::Solid(*color),
            ),
            Shape::Path {
                points,
                width,
                color,
            } => ctx.stroke_path(&open(points), &Stroke::new(*width), Brush::Solid(*color)),
            Shape::Frame { rect, fill, edge } => {
                let path = open(&corners(rect)).close();
                if let Some(color) = fill {
                    ctx.fill_path(&path, Brush::Solid(*color));
                }
                if let Some((width, color)) = edge {
                    ctx.stroke_path(&path, &Stroke::new(*width), Brush::Solid(*color));
                }
            }
            Shape::Head {
                tip,
                from,
                length,
                half,
                color,
            } => {
                let [a, b] = wings(*tip, *from, *length, *half);
                ctx.fill_path(&open(&[*tip, a, b]).close(), Brush::Solid(*color));
            }
        }
    }
}

/// A layer of `width` x `height` drawing `shapes`; it takes no pointer event, so the surface under it gets them.
pub(crate) fn layer(shapes: Vec<Shape>, width: f32, height: f32) -> Div {
    div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .w(width)
        .h(height)
        .pointer_events_none()
        .child(
            canvas(move |ctx, _| paint(ctx, &shapes))
                .redraw_while(|| false)
                .w(width)
                .h(height),
        )
}

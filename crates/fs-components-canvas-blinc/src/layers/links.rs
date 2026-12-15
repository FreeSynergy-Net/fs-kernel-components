//! The connectors between the items.
//!
//! Pattern: View function – a line from the border of one item to the border of the other with an arrow head at the end; a
//! selected connector is drawn thicker in the accent. Drawn under the items, so a line never covers a card.

use blinc_layout::div::Div;
use fs_components_canvas::{Canvas, Target};
use fs_components_fields::Look;
use fs_components_form::capability::{Edge, Links};

use crate::look::DrawLook;
use crate::rect::ScreenRect;
use crate::shapes::{Shape, layer};

fn shapes_of(
    canvas: &Canvas,
    edge: &Edge,
    selected: bool,
    look: &Look,
    draw: &DrawLook,
) -> Vec<Shape> {
    let place = |item| {
        canvas
            .items()
            .placement(item)
            .map(|p| ScreenRect::of(canvas, &p.bounds()))
    };
    let (Some(from), Some(to)) = (place(&edge.from), place(&edge.to)) else {
        return Vec::new();
    };
    let (start, end) = (
        from.edge_towards(to.middle()),
        to.edge_towards(from.middle()),
    );
    let palette = look.palette();
    let color = Look::color(if selected {
        palette.accent_text
    } else {
        palette.text_weak
    });
    let (length, half) = draw.head();
    vec![
        Shape::Line {
            from: start,
            to: end,
            width: draw.link(selected),
            color,
        },
        Shape::Head {
            tip: end,
            from: start,
            length,
            half,
            color,
        },
    ]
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

//! The items of the canvas.
//!
//! Pattern: View function – one box per item at the place the canvas says, in the style's colours; a selected item has the
//! accent border and the resize handle. The words come from the source's `Face`. Items take no pointer event: the canvas finds
//! what lies under the pointer.

use blinc_layout::div::{Div, div};
use fs_components_canvas::{Canvas, Target};
use fs_components_fields::Look;

use crate::look::DrawLook;
use crate::rect::ScreenRect;
use crate::{CanvasSource, Face, Surface};

fn ground(look: &Look, face: &Face, selected: bool) -> blinc_core::Color {
    let palette = look.palette();
    Look::color(match (selected, face.surface()) {
        (true, _) => palette.selected,
        (false, Surface::Card) => palette.panel,
        (false, Surface::Note) => palette.field,
    })
}

fn card(rect: &ScreenRect, face: &Face, selected: bool, look: &Look, draw: &DrawLook) -> Div {
    let palette = look.palette();
    let edge = if selected {
        palette.accent_text
    } else {
        palette.border
    };
    let space = look.style.spacing;
    let text = &look.style.text;
    let mut inner = div()
        .absolute()
        .left(rect.x)
        .top(rect.y)
        .w(rect.w)
        .h(rect.h)
        .p(space.s)
        .flex_col()
        .gap(space.xs)
        .overflow_clip()
        .rounded(look.style.radii.card)
        .bg(ground(look, face, selected))
        .border(draw.border(selected), Look::color(edge))
        .pointer_events_none()
        .child(look.text(face.title(), text.body, palette.text));
    if let Some(body) = face.body() {
        inner = inner.child(look.text(body, text.caption, palette.text_weak));
    }
    inner
}

/// The little square on the far corner of a selected item.
fn handle(rect: &ScreenRect, look: &Look, draw: &DrawLook) -> Div {
    let side = draw.handle();
    let far = rect.far();
    div()
        .absolute()
        .left(far.x - side / 2.0)
        .top(far.y - side / 2.0)
        .w(side)
        .h(side)
        .bg(Look::color(look.palette().accent_text))
        .pointer_events_none()
}

/// The items of `canvas`, lowest layer first, `width` x `height`.
pub(crate) fn cards(
    canvas: &Canvas,
    source: &dyn CanvasSource,
    look: &Look,
    draw: &DrawLook,
    width: f32,
    height: f32,
) -> Div {
    let selected = canvas.selected();
    let mut items = canvas.items().all();
    items.sort_by_key(|(_, placement)| placement.layer());
    let mut layer = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .w(width)
        .h(height)
        .pointer_events_none();
    for (key, placement) in items {
        let rect = ScreenRect::of(canvas, &placement.bounds());
        let chosen = selected.contains(&Target::Item(key.clone()));
        layer = layer.child(card(&rect, &source.face(&key), chosen, look, draw));
        if chosen {
            layer = layer.child(handle(&rect, look, draw));
        }
    }
    layer
}

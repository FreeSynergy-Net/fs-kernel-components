//! The items of the canvas.
//!
//! Pattern: View function – one box per item at the place the canvas says, in the style's colours; a selected item has the
//! accent border and the resize handle. The words come from the source's `Face`. Items take no pointer event: the canvas finds
//! what lies under the pointer.

use blinc_layout::div::{Div, div};
use fs_components_canvas::{Band, Canvas, FitRules, Target, TextRole};
use fs_components_fields::Look;
use fs_components_form::capability::Viewport;

use super::lines;
use crate::BlincMeasure;
use crate::look::DrawLook;
use crate::rect::{ScreenRect, Spot};
use crate::shapes::{Shape, layer};
use crate::{CanvasSource, Face, Surface};

fn ground(look: &Look, face: &Face, selected: bool) -> blinc_core::Color {
    let palette = look.palette();
    Look::color(match (selected, face.surface()) {
        (true, _) => palette.selected,
        (false, Surface::Note) => palette.field,
        (false, _) => palette.panel,
    })
}

/// The text lines of an item at the scale of the view: padding, gap and font sizes grow and shrink with the zoom; what does
/// not fit is cut with the ellipsis, text too small to read is left out.
fn card(
    rect: &ScreenRect,
    face: &Face,
    selected: bool,
    scale: f32,
    way: &Ways<'_>,
    draw: &DrawLook,
) -> Div {
    let look = way.look;
    let palette = look.palette();
    let edge = if selected {
        palette.accent_text
    } else {
        palette.border
    };
    let (pad, gap) = way.rules.spacing();
    let (pad, gap) = (px_of(pad.get()) * scale, px_of(gap.get()) * scale);
    let mut inner = div()
        .absolute()
        .left(rect.x)
        .top(rect.y)
        .w(rect.w)
        .h(rect.h)
        .min_w(rect.w)
        .max_w(rect.w)
        .min_h(rect.h)
        .max_h(rect.h)
        .p_px(pad)
        .flex_col()
        .gap_px(gap)
        .overflow_clip()
        .rounded(look.style.radii.card)
        .bg(ground(look, face, selected))
        .border(draw.border(selected), Look::color(edge))
        .pointer_events_none();
    let room = ((rect.w - 2.0 * pad).max(0.0), (rect.h - 2.0 * pad).max(0.0));
    let min_font = px_of(way.rules.min_font().get());
    let ellipsis = way.rules.ellipsis();
    let title_size = way.measure.size(TextRole::Title) * scale;
    let caption_size = way.measure.size(TextRole::Caption) * scale;
    let (title_h, caption_h) = (
        lines::line_height(title_size, way.measure.line()),
        lines::line_height(caption_size, way.measure.line()),
    );
    let mut left = room.1;
    if title_size >= min_font {
        // with a line below, one line of it stays reserved
        let reserve = if face.body().is_some() && caption_size >= min_font {
            caption_h + gap
        } else {
            0.0
        };
        let most = rows(left - reserve, title_h, gap).max(usize::from(left >= title_h));
        for line in lines::fitted(face.title(), title_size, room.0, most, ellipsis) {
            inner = inner.child(look.text(line, title_size, palette.text));
            left -= title_h + gap;
        }
    }
    if let Some(body) = face.body().filter(|_| caption_size >= min_font) {
        for line in lines::fitted(
            body,
            caption_size,
            room.0,
            rows(left, caption_h, gap),
            ellipsis,
        ) {
            inner = inner.child(look.text(line, caption_size, palette.text_weak));
        }
    }
    inner
}

/// How many lines of `height` with `gap` between them fit `room`.
fn rows(room: f32, height: f32, gap: f32) -> usize {
    if height <= 0.0 || room < height {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        ((room + gap) / (height + gap)).floor() as usize
    }
}

#[allow(clippy::cast_possible_truncation)]
fn px_of(value: f64) -> f32 {
    value as f32
}

/// What the item layer needs besides the model: the style, the rules of the text and the measure.
pub(crate) struct Ways<'a> {
    pub look: &'a Look,
    pub rules: &'a FitRules,
    pub measure: &'a BlincMeasure,
}

/// A plain drawn box: the border only.
fn outline(rect: &ScreenRect, selected: bool, look: &Look, draw: &DrawLook) -> Div {
    let palette = look.palette();
    div()
        .absolute()
        .left(rect.x)
        .top(rect.y)
        .w(rect.w)
        .h(rect.h)
        .border(
            draw.border(selected),
            Look::color(if selected {
                palette.accent_text
            } else {
                palette.text
            }),
        )
        .pointer_events_none()
}

/// A plain drawn line across the box of the item.
fn segment(
    rect: &ScreenRect,
    rising: bool,
    selected: bool,
    look: &Look,
    draw: &DrawLook,
    size: (f32, f32),
) -> Div {
    let palette = look.palette();
    let far = rect.far();
    let (from, to) = if rising {
        (
            Spot {
                x: rect.x,
                y: far.y,
            },
            Spot {
                x: far.x,
                y: rect.y,
            },
        )
    } else {
        (
            Spot {
                x: rect.x,
                y: rect.y,
            },
            far,
        )
    };
    layer(
        vec![Shape::Line {
            from,
            to,
            width: draw.border(selected),
            color: Look::color(if selected {
                palette.accent_text
            } else {
                palette.text
            }),
        }],
        size.0,
        size.1,
    )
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

/// The items of `canvas` that lie in `band`, back to front, `width` x `height`.
pub(crate) fn cards(
    canvas: &Canvas,
    source: &dyn CanvasSource,
    way: &Ways<'_>,
    draw: &DrawLook,
    band: Band,
    (width, height): (f32, f32),
) -> Div {
    let look = way.look;
    let selected = canvas.selected();
    let scale = px_of(canvas.view().scale().get());
    let mut stack = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .w(width)
        .h(height)
        .pointer_events_none();
    for entry in canvas.stacked().into_iter().filter(|e| e.band == band) {
        let rect = ScreenRect::of(canvas, &entry.placement.bounds());
        let chosen = selected.contains(&Target::Item(entry.key.clone()));
        let face = source.face(&entry.key);
        stack = stack.child(match face.surface() {
            Surface::Box => outline(&rect, chosen, look, draw),
            Surface::Segment { rising } => {
                segment(&rect, rising, chosen, look, draw, (width, height))
            }
            _ => card(&rect, &face, chosen, scale, way, draw),
        });
        if chosen {
            stack = stack.child(handle(&rect, look, draw));
        }
    }
    stack
}

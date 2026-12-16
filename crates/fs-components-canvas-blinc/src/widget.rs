//! The canvas as an element.
//!
//! Pattern: Adapter – Blinc events in, orders of the model out; the model's state in, Blinc elements out. The pointer handlers sit
//! on a stable surface, the layers inside it are one live area drawn again after each change, so a drag is never cut by a redraw.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::ElementBuilder;
use fs_components_canvas::tool::Button;
use fs_components_canvas::{Band, Canvas};
use fs_components_core::keys::bind_keys;
use fs_components_fields::Look;
use fs_components_form::key::KeyEvent;
use fs_components_form::view2d::Steps;

use crate::host::{Host, pixel_at};
use crate::layers::{Ways, backdrop, cards, links, overlay, toolbar};
use crate::{CanvasSource, action::Action};

/// The button of a Blinc mouse button: the main one and the middle one only.
fn button_of(code: u8) -> Option<Button> {
    match code {
        0 => Some(Button::Primary),
        1 => Some(Button::Middle),
        _ => None,
    }
}

/// Pattern: Adapter – the Canvas model on screen.
pub struct CanvasWidget {
    host: Arc<Host>,
}

impl CanvasWidget {
    /// A widget over `canvas` (the model, with its binding to the owner of the items), reading and drawing `source` in `look`.
    pub fn new(canvas: Arc<Canvas>, source: Arc<dyn CanvasSource>, look: Look) -> Self {
        Self {
            host: Arc::new(Host::new(canvas, source, look)),
        }
    }

    /// The host, for the steps of a picture.
    pub(crate) fn host(&self) -> &Arc<Host> {
        &self.host
    }

    /// The model.
    pub fn canvas(&self) -> &Arc<Canvas> {
        &self.host.canvas
    }

    /// The element of `width` x `height` pixels.
    pub fn build(&self, width: f32, height: f32) -> impl ElementBuilder + use<> {
        let host = Arc::clone(&self.host);
        host.resize(width, height);
        host.read();
        let ground = Look::color(host.look.palette().ground);
        let gap = host.look.style.spacing.m;
        let press = {
            let host = Arc::clone(&host);
            Arc::new(move |action: Action| host.act(&action)) as Arc<dyn Fn(Action) + Send + Sync>
        };
        let scene = {
            let host = Arc::clone(&host);
            host.live.view("scene", {
                let host = Arc::clone(&host);
                move || scene(&host, width, height)
            })
        };
        let bar = {
            let host = Arc::clone(&host);
            host.live.view("toolbar", {
                let host = Arc::clone(&host);
                move || toolbar(&host.canvas, &host.icons, &host.look, &host.draw, &press)
            })
        };
        div()
            .relative()
            .w(width)
            .h(height)
            .overflow_clip()
            .child(surface(&host, width, height, ground).child(scene))
            .child(div().absolute().left(gap).top(gap).child(bar))
    }
}

/// The layers, bottom to top.
fn scene(host: &Host, width: f32, height: f32) -> Div {
    let (canvas, look, draw) = (&host.canvas, &host.look, &host.draw);
    let ways = Ways {
        look,
        rules: canvas.fit_rules(),
        measure: &host.measure,
    };
    div()
        .relative()
        .w(width)
        .h(height)
        .children(canvas.stack_order().bands().iter().map(|band| match band {
            Band::Backdrop => backdrop(canvas, look, draw, width, height),
            Band::Edges => links(canvas, look, draw, width, height),
            Band::Overlay => overlay(canvas, look, draw, width, height),
            Band::Notes | Band::Items | Band::Chosen => cards(
                canvas,
                host.source.as_ref(),
                &ways,
                draw,
                *band,
                (width, height),
            ),
        }))
}

/// The stable box that takes the pointer, the wheel and the keys.
fn surface(host: &Arc<Host>, width: f32, height: f32, ground: blinc_core::Color) -> Div {
    let (down, drag, end, up, wheel, keys) = (
        Arc::clone(host),
        Arc::clone(host),
        Arc::clone(host),
        Arc::clone(host),
        Arc::clone(host),
        Arc::clone(host),
    );
    let origin = Arc::new(std::sync::Mutex::new((0.0_f32, 0.0_f32)));
    let origin_down = Arc::clone(&origin);
    let base = div()
        .relative()
        .w(width)
        .h(height)
        .bg(ground)
        .on_mouse_down(move |ctx| {
            if let Some(button) = button_of(ctx.mouse_button) {
                *origin_down
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    (ctx.local_x, ctx.local_y);
                down.press(button, pixel_at(ctx.local_x, ctx.local_y));
            }
        })
        .on_drag(move |ctx| {
            let (x, y) = *origin
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            drag.drag(pixel_at(x + ctx.drag_delta_x, y + ctx.drag_delta_y));
        })
        .on_drag_end(move |_| end.release(None))
        .on_mouse_up(move |ctx| up.release(Some(pixel_at(ctx.local_x, ctx.local_y))))
        .on_scroll(move |ctx| {
            let steps = if ctx.scroll_delta_y < 0.0 { 1 } else { -1 };
            wheel.zoom_at(Steps::new(steps), pixel_at(ctx.local_x, ctx.local_y));
        });
    bind_keys(base, Arc::new(move |event: KeyEvent| keys.key(event.key)))
}

//! The host: the part that turns what the person does into orders of the model and shows the answer.
//!
//! Pattern: Mediator – the Blinc handlers, the toolbar and the keys tell the host; the host tells the canvas, lets the owner of
//! the items decide (through the canvas's binding), reads the items again and asks the live area to draw. The canvas is never
//! changed from any other place.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_canvas::tool::{Button, Phase};
use fs_components_canvas::{Canvas, CanvasCommand, Class, Direction, ToolName};
use fs_components_core::live::Live;
use fs_components_fields::Look;
use fs_components_form::capability::Viewport;
use fs_components_form::key::Key;
use fs_components_form::view2d::{Coord, Extent, Pixel, Steps};

use crate::action::Action;
use crate::look::DrawLook;
use crate::toolbar_look::ToolbarIcons;
use crate::{BlincMeasure, CanvasSource, Surface};

/// The least time between two draws caused by a pointer move (milliseconds); a drag must not starve the frames.
const DRAW_GAP_MS: u64 = 16;

/// Pattern: State – the button and the last place of the press that is not yet released.
#[derive(Clone, Copy)]
struct Press {
    button: Button,
    last: Pixel,
}

/// Pattern: Mediator – everything the widget shares between its handlers.
pub(crate) struct Host {
    pub(crate) canvas: Arc<Canvas>,
    pub(crate) source: Arc<dyn CanvasSource>,
    pub(crate) look: Look,
    pub(crate) draw: DrawLook,
    pub(crate) icons: ToolbarIcons,
    pub(crate) measure: BlincMeasure,
    pub(crate) live: Live,
    press: Mutex<Option<Press>>,
}

/// A place in the toolkit's pixels as a [`Pixel`].
pub(crate) fn pixel_at(x: f32, y: f32) -> Pixel {
    Pixel::of(
        Coord::saturating(f64::from(x)),
        Coord::saturating(f64::from(y)),
    )
}

impl Host {
    /// A host over `canvas` and `source`, drawing in `look`.
    pub(crate) fn new(canvas: Arc<Canvas>, source: Arc<dyn CanvasSource>, look: Look) -> Self {
        Self {
            canvas,
            source,
            look,
            draw: DrawLook::standard(),
            icons: ToolbarIcons::standard(),
            measure: BlincMeasure::new(&look),
            live: Live::new().gap(DRAW_GAP_MS),
            press: Mutex::new(None),
        }
    }

    /// Take what the owner has now (what is selected and gone is forgotten by the canvas).
    pub(crate) fn read(&self) {
        let reading = self.source.read();
        let classes = reading
            .items
            .iter()
            .map(|(key, _)| {
                let class = match self.source.face(key).surface() {
                    Surface::Note => Class::Note,
                    _ => Class::Item,
                };
                (key.clone(), class)
            })
            .collect();
        let _told = self.canvas.renew(reading.items, reading.edges);
        self.canvas.items().classify(classes);
        self.canvas.renew_ends(reading.ends);
    }

    /// The view is `width` x `height` pixels.
    pub(crate) fn resize(&self, width: f32, height: f32) {
        if let Ok(extent) = Extent::new(f64::from(width), f64::from(height)) {
            let _told = self.canvas.viewport().resize(extent);
        }
    }

    /// Carry out what the tool asked, let the owner decide, read again, draw.
    fn carry_out(&self, commands: &[CanvasCommand]) {
        for command in commands {
            let _told = self.canvas.order(command);
        }
        if !commands.is_empty() {
            self.read();
        }
        self.live.refresh();
    }

    /// A pointer event at `at`.
    pub(crate) fn pointer(&self, phase: Phase, button: Button, at: Pixel) {
        let commands = self.canvas.pointer(phase, button, at);
        self.carry_out(&commands);
    }

    /// The button went down at `at`.
    pub(crate) fn press(&self, button: Button, at: Pixel) {
        *self.press.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(Press { button, last: at });
        self.pointer(Phase::Down, button, at);
    }

    /// The pointer moved with the button down, to `at`.
    pub(crate) fn drag(&self, at: Pixel) {
        let held = {
            let mut guard = self.press.lock().unwrap_or_else(PoisonError::into_inner);
            guard.as_mut().map(|press| {
                press.last = at;
                press.button
            })
        };
        if let Some(button) = held {
            self.pointer(Phase::Drag, button, at);
        }
    }

    /// The button came up (at `at` when the toolkit knows where, else where it was last).
    pub(crate) fn release(&self, at: Option<Pixel>) {
        let held = self
            .press
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(press) = held {
            self.pointer(Phase::Up, press.button, at.unwrap_or(press.last));
        }
    }

    /// The wheel turned: `steps` around `anchor`.
    pub(crate) fn zoom_at(&self, steps: Steps, anchor: Pixel) {
        let _told = self.canvas.zoom_at(steps, anchor);
        self.live.refresh();
    }

    /// A toolbar button was pressed.
    pub(crate) fn act(&self, action: &Action) {
        match action {
            Action::Use(name) => self.use_tool(name),
            Action::ZoomIn => {
                let _told = self.canvas.zoom_by(Steps::new(1));
            }
            Action::ZoomOut => {
                let _told = self.canvas.zoom_by(Steps::new(-1));
            }
            Action::Fit => {
                let _told = self.canvas.fit_all();
            }
        }
        self.live.refresh();
    }

    fn use_tool(&self, name: &ToolName) {
        let _told = self.canvas.toolbox().activate(name);
    }

    /// A key; says whether the canvas used it.
    pub(crate) fn key(&self, key: Key) -> bool {
        let way = match key {
            Key::Left => Some(Direction::Left),
            Key::Right => Some(Direction::Right),
            Key::Up => Some(Direction::Up),
            Key::Down => Some(Direction::Down),
            Key::Home => {
                self.act(&Action::Fit);
                return true;
            }
            _ => None,
        };
        way.is_some_and(|way| {
            self.carry_out(&self.canvas.nudge(way));
            true
        })
    }
}

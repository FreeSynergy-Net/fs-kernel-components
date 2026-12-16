//! The canvas as a picture, drawn without a window.
//!
//! Pattern: Facade over `draw_to_png` – the steps tell the canvas what a person would do (choose a tool, press, drag, release)
//! before the picture is taken; the same host and the same layers as the window draw it.

use std::path::Path;

use fs_components_canvas::ToolName;
use fs_components_canvas::tool::Button;
use fs_components_form::view2d::Pixel;
use fs_components_render::{Canvas as Page, draw_to_png};

use super::ShellError;
use crate::CanvasWidget;
use crate::action::Action;

/// One thing a person does, applied before the picture is taken.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Choose the tool of this name.
    Tool(ToolName),
    /// Press the main button here.
    Press(Pixel),
    /// Move with the button down to here.
    Drag(Pixel),
    /// Let the button go here.
    Release(Pixel),
    /// Show every item whole.
    Fit,
    /// Zoom in one step.
    ZoomIn,
    /// Zoom out one step.
    ZoomOut,
}

/// What to draw: the size and what is done first.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Picture {
    /// Width in pixels (not 0).
    pub width: u32,
    /// Height in pixels (not 0).
    pub height: u32,
    /// What the person does first.
    pub steps: Vec<Step>,
}

impl Picture {
    /// A picture of `width` x `height` with no steps.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            steps: Vec::new(),
        }
    }
}

/// Apply the steps to `widget` and write a PNG of `picture`'s size to `path`.
///
/// # Errors
/// [`ShellError`] if the size is 0, there is no graphics adapter, or the picture cannot be written.
pub fn snapshot(widget: &CanvasWidget, picture: &Picture, path: &Path) -> Result<(), ShellError> {
    let page = Page::new(picture.width, picture.height, "").with_window_styles();
    #[allow(clippy::cast_precision_loss)] // picture sizes are far below 2^23
    let (w, h) = (picture.width as f32, picture.height as f32);
    widget.prepare(w, h);
    for step in &picture.steps {
        widget.do_step(step);
    }
    draw_to_png(&page, |w, h| widget.build(w, h), || {}, path)
        .map_err(|e| ShellError(e.to_string()))
}

impl CanvasWidget {
    /// The size is known before the first step (the pixels of the steps are the view's).
    fn prepare(&self, width: f32, height: f32) {
        self.host().resize(width, height);
        self.host().read();
    }

    fn do_step(&self, step: &Step) {
        let host = self.host();
        match step {
            Step::Tool(name) => host.act(&Action::Use(name.clone())),
            Step::Press(at) => host.press(Button::Primary, *at),
            Step::Drag(at) => host.drag(*at),
            Step::Release(at) => host.release(Some(*at)),
            Step::Fit => host.act(&Action::Fit),
            Step::ZoomIn => host.act(&Action::ZoomIn),
            Step::ZoomOut => host.act(&Action::ZoomOut),
        }
    }
}

//! `fs-components-canvas-blinc`: the Blinc boundary of the Canvas (H-3 slice 3b). It DRAWS the model of
//! `fs-components-canvas` (items, connectors, selection, overlay of the active tool, backdrop, toolbox) and DRIVES it: Blinc
//! pointer, wheel and key events become `Canvas::pointer`, `Canvas::nudge` and zoom orders; what the owner of the items
//! decides comes back through `CanvasSource` and a fresh read.
//!
//! Colours, sizes and fonts come from the style (`Look`), the strokes from `data/draw.toml`, the icons by freedesktop name
//! from the icon set; no icon, colour or size is written in code. The crate is unpublished (Blinc stays behind this API); a
//! window is [`launch`], a picture without a window is [`snapshot`].
//!
//! Pattern: Facade – this file only declares modules and re-exports the public API; each module names its own pattern.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod action;
mod face;
mod form_painter;
pub mod form_view;
mod host;
mod layers;
mod look;
mod measure;
mod rect;
mod shapes;
mod shell;
mod source;
mod toolbar_look;
mod widget;

pub use face::{Face, Surface};
pub use form_painter::BlincPainter;
pub use measure::{BlincMeasure, fitted_size};
pub use shell::{Options, Picture, ShellError, Step, launch, snapshot};
pub use source::{CanvasSource, Reading};
pub use widget::CanvasWidget;

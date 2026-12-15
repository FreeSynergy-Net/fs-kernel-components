//! A window with nothing but the canvas.
//!
//! Pattern: Facade over `WindowedApp` – a bare app for trying the canvas and for the simplest program; a real program puts a
//! `CanvasWidget` into its own layout.

use blinc_app::prelude::WindowConfig;
use blinc_app::windowed::WindowedApp;
use blinc_theme::ColorScheme;
use fs_components_fields::Look;
use fs_components_styles::StyleId;

use super::ShellError;
use crate::CanvasWidget;

/// Window settings.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Options {
    /// Window title.
    pub title: String,
    /// Initial width in logical pixels.
    pub width: u32,
    /// Initial height in logical pixels.
    pub height: u32,
    /// The style the canvas is drawn in.
    pub style: StyleId,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            title: "Canvas".into(),
            width: 1100,
            height: 720,
            style: StyleId::Admin,
        }
    }
}

impl Options {
    /// The look for the appearance of the system.
    #[must_use]
    pub fn look(&self) -> Look {
        Look::new(
            self.style,
            matches!(blinc_theme::detect_system_color_scheme(), ColorScheme::Dark),
        )
    }
}

/// Open a window with `widget` and run until it is closed.
///
/// # Errors
/// [`ShellError`] if the window or the graphics cannot be started.
pub fn launch(options: &Options, widget: CanvasWidget) -> Result<(), ShellError> {
    fs_components_render::register_fonts();
    let config = WindowConfig {
        title: options.title.clone(),
        width: options.width,
        height: options.height,
        ..Default::default()
    };
    WindowedApp::run_with_theme(
        config,
        fs_components_render::bundle(""),
        blinc_theme::detect_system_color_scheme(),
        move |ctx| widget.build(ctx.width, ctx.height),
    )
    .map_err(|e| ShellError(e.to_string()))
}

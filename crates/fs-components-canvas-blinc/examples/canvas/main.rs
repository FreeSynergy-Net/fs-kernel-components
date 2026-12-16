//! The canvas over a fake in-memory board: a few cards, a note and connectors, no store.
//!
//! Pattern: Strategy (a `CanvasSource` and a `Binding`) – shows that the canvas needs nothing but the two traits; the board here
//! says Yes to every order, as a module that owns the items would.
//!
//! `cargo run -p fs-components-canvas-blinc --example canvas` opens a window (tools: select, connector, note and one per frame kind of the
//! sample; wheel zooms, middle button pans); `... --example canvas -- --snapshot out.png` writes a picture instead (no window).

mod board;

use std::sync::Arc;

use fs_components_canvas::{Binding, Canvas, ToolName};
use fs_components_canvas_blinc::{CanvasWidget, Options, Picture, Step, launch, snapshot};
use fs_components_core::icon_named::set_icon_theme;
use fs_components_core::icon_theme::{IconTheme, default_base_dirs};
use fs_components_form::state::{Allowed, Aspect, HasState};
use fs_components_form::view2d::{Extent, Limits, Pixel, View2d};
use fs_kernel_decision::Ruling;
use fs_types::contract_name::CheckedName;

use board::{Board, SAMPLE};

/// Look the icons of the toolbar up in the icon set the sample names.
fn use_icon_theme() {
    let sample: toml::Table = SAMPLE.parse().expect("the sample is TOML");
    let theme = sample
        .get("icon_theme")
        .and_then(toml::Value::as_str)
        .and_then(|name| IconTheme::open(&default_base_dirs(), name));
    set_icon_theme(theme);
}

fn widget(options: &Options) -> CanvasWidget {
    use_icon_theme();
    let board = Arc::new(Board::from_sample());
    let view = View2d::new(
        Extent::new(f64::from(options.width), f64::from(options.height)).expect("a size"),
        Limits::standard(),
    );
    let canvas = Arc::new(Canvas::new(view, Arc::clone(&board) as Arc<dyn Binding>));
    // The decider of this program: the canvas is shown, usable and writable.
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(canvas.as_ref(), aspect, Ruling::Yes(Allowed));
    }
    CanvasWidget::new(canvas, board, options.look())
}

fn pixel(x: f64, y: f64) -> Pixel {
    Pixel::new(x, y).expect("finite")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let options = Options::default();
    let shown = widget(&options);
    if let Some(at) = args.iter().position(|a| a == "--snapshot") {
        let path = args.get(at + 1).ok_or("--snapshot needs a file name")?;
        let mut picture = Picture::new(options.width, options.height);
        // Press "Check" and drag it a little: the card is selected and its shadow shows where it would go.
        let (cx, cy) = (
            f64::from(options.width) / 2.0,
            f64::from(options.height) / 2.0,
        );
        // Draw a rectangle and a line (the owner says Yes), then hold an ellipse band, not yet let go.
        let (rect, line, ellipse) = (
            ToolName::parse("tool.frame.rect")?,
            ToolName::parse("tool.frame.line")?,
            ToolName::parse("tool.frame.ellipse")?,
        );
        picture.steps = vec![
            Step::Tool(rect),
            Step::Press(pixel(cx + 230.0, cy + 120.0)),
            Step::Drag(pixel(cx + 330.0, cy + 200.0)),
            Step::Release(pixel(cx + 330.0, cy + 200.0)),
            Step::Tool(line),
            Step::Press(pixel(cx - 330.0, cy + 200.0)),
            Step::Drag(pixel(cx - 150.0, cy + 130.0)),
            Step::Release(pixel(cx - 150.0, cy + 130.0)),
            Step::Tool(ellipse),
            Step::Press(pixel(cx + 40.0, cy + 190.0)),
            Step::Drag(pixel(cx + 160.0, cy + 280.0)),
        ];
        snapshot(&shown, &picture, std::path::Path::new(path))?;
        println!("wrote {path}, {} selected", shown.canvas().selected().len());
        return Ok(());
    }
    launch(&options, shown)?;
    Ok(())
}

//! The canvas over a fake in-memory board: a few cards, a note and connectors, no store.
//!
//! Pattern: Strategy (a `CanvasSource` and a `Binding`) – shows that the canvas needs nothing but the two traits; the board here
//! says Yes to every order, as a module that owns the items would.
//!
//! `cargo run -p fs-components-canvas-blinc --example canvas` opens a window (tools: select, connector, note and one per frame kind of the
//! sample; wheel zooms, middle button pans); `... --example canvas -- --snapshot out.png` writes a picture instead (no window).

mod board;

use std::sync::Arc;

use fs_components_canvas::{Binding, Canvas, EdgeStyle, ToolName};
use fs_components_canvas_blinc::{
    BlincMeasure, CanvasWidget, Options, Picture, Step, launch, snapshot,
};
use fs_components_core::icon_named::set_icon_theme;
use fs_components_core::icon_theme::{IconTheme, default_base_dirs};
use fs_components_form::state::{Allowed, Aspect, HasState};
use fs_components_form::view2d::{Extent, Limits, Pixel, View2d};
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;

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

fn widget(options: &Options, style: Option<&str>) -> CanvasWidget {
    use_icon_theme();
    let look = options.look();
    let board = Arc::new(Board::from_sample(Box::new(BlincMeasure::new(&look))));
    let view = View2d::new(
        Extent::new(f64::from(options.width), f64::from(options.height)).expect("a size"),
        Limits::standard(),
    );
    let mut canvas = Canvas::new(view, Arc::clone(&board) as Arc<dyn Binding>);
    if let Some(word) = style {
        let name = EdgeStyle::parse(word).expect("an edge style word");
        let route = canvas
            .edge_styles()
            .named(&name)
            .expect("a known edge style");
        canvas = canvas.with_edge_route(route);
    }
    let canvas = Arc::new(canvas);
    // The decider of this program: the canvas is shown, usable and writable.
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(canvas.as_ref(), aspect, Ruling::Yes(Allowed));
    }
    CanvasWidget::new(canvas, board, look)
}

fn pixel(x: f64, y: f64) -> Pixel {
    Pixel::new(x, y).expect("finite")
}

/// The value after `name` in the arguments.
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|at| args.get(at + 1))
        .map(String::as_str)
}

/// What a person does before the picture, by case word. `plain` = nothing; `shapes` = draw a rectangle, a line and an ellipse
/// band; `preview` = drag a link end over the corner of a node (not let go); `fixed` = connect to a corner of a node and move
/// the node; `auto` = connect to the middle of a node.
fn steps_of(case: &str, options: &Options) -> Result<Vec<Step>, Box<dyn std::error::Error>> {
    let (cx, cy) = (
        f64::from(options.width) / 2.0,
        f64::from(options.height) / 2.0,
    );
    let at = |x: f64, y: f64| pixel(cx + x, cy + y);
    let (rect, line, ellipse, connector, select) = (
        ToolName::parse("tool.frame.rect")?,
        ToolName::parse("tool.frame.line")?,
        ToolName::parse("tool.frame.ellipse")?,
        ToolName::parse("tool.connector")?,
        ToolName::parse("tool.select")?,
    );
    Ok(match case {
        "plain" => Vec::new(),
        "shapes" => vec![
            Step::Tool(rect),
            Step::Press(at(230.0, 120.0)),
            Step::Drag(at(330.0, 200.0)),
            Step::Release(at(330.0, 200.0)),
            Step::Tool(line),
            Step::Press(at(-330.0, 200.0)),
            Step::Drag(at(-150.0, 130.0)),
            Step::Release(at(-150.0, 130.0)),
            Step::Tool(ellipse),
            Step::Press(at(40.0, 190.0)),
            Step::Drag(at(160.0, 280.0)),
        ],
        "preview" => vec![
            Step::Tool(connector),
            Step::Press(at(60.0, 85.0)),
            Step::Drag(at(150.0, 20.0)),
            Step::Drag(at(262.0, -53.0)),
        ],
        "fixed" => vec![
            Step::Tool(connector),
            Step::Press(at(-230.0, -105.0)),
            Step::Drag(at(262.0, 33.0)),
            Step::Release(at(262.0, 33.0)),
            Step::Tool(select),
            Step::Press(at(360.0, -10.0)),
            Step::Drag(at(440.0, 90.0)),
            Step::Release(at(440.0, 90.0)),
        ],
        "auto" => vec![
            Step::Tool(connector),
            Step::Press(at(-230.0, -105.0)),
            Step::Drag(at(60.0, 85.0)),
            Step::Release(at(60.0, 85.0)),
        ],
        other => return Err(format!("unknown case {other}").into()),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let options = Options::default();
    let shown = widget(&options, option(&args, "--style"));
    if let Some(path) = option(&args, "--snapshot") {
        let mut picture = Picture::new(options.width, options.height);
        let mut steps = Vec::new();
        for _ in 0..option(&args, "--zoom-out").map_or(0, |n| n.parse().unwrap_or(0)) {
            steps.push(Step::ZoomOut);
        }
        steps.extend(steps_of(
            option(&args, "--case").unwrap_or("shapes"),
            &options,
        )?);
        picture.steps = steps;
        snapshot(&shown, &picture, std::path::Path::new(path))?;
        println!("wrote {path}, {} selected", shown.canvas().selected().len());
        return Ok(());
    }
    launch(&options, shown)?;
    Ok(())
}

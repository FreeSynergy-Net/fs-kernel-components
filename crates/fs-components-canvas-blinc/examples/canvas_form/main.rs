//! The canvas as the view of the block `canvas`, over a fake drawing module: the form `cards-on-canvas` with the frame kinds, the
//! write port of a host, no store.
//!
//! Pattern: Abstract Factory (`View`) driven through the host's contracts only – shows that the view needs a `FormInput`, a `FormWrite`
//! and a `reread`; the module here does what `create` asks (a new shape), as a drawing module behind the forms host would.
//!
//! `cargo run -p fs-components-canvas-blinc --example canvas_form -- --snapshot out.png` writes a picture (no window).

mod module;

use std::sync::Arc;

use fs_components_canvas::ToolName;
use fs_components_canvas_blinc::form_view::View;
use fs_components_canvas_blinc::{Options, Picture, Step, snapshot};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::icon_named::set_icon_theme;
use fs_components_core::icon_theme::{IconTheme, default_base_dirs};
use fs_components_form::form_write::FormWrite;
use fs_components_form::state::{Allowed, Aspect, HasState};
use fs_components_form::view2d::Pixel;
use fs_components_words::Locale;
use fs_kernel_decision::Ruling;
use fs_types::contract_name::CheckedName;

use module::{Module, SAMPLE};

fn pixel(x: f64, y: f64) -> Pixel {
    Pixel::new(x, y).expect("finite")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let Some(at) = args.iter().position(|a| a == "--snapshot") else {
        println!("the window comes with the forms host; use `-- --snapshot out.png`");
        return Ok(());
    };
    let path = args.get(at + 1).ok_or("--snapshot needs a file name")?;
    let sample: toml::Table = SAMPLE.parse()?;
    let theme = sample
        .get("icon_theme")
        .and_then(toml::Value::as_str)
        .and_then(|name| IconTheme::open(&default_base_dirs(), name));
    set_icon_theme(theme);

    let options = Options::default();
    let module = Arc::new(Module::from_sample());
    let again = Arc::clone(&module);
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (options.style, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::clone(&module) as Arc<dyn FormWrite>,
        Arc::new(move || again.form()),
    );
    fs_components_render::ensure_context_state();
    fs_components_render::init_host_theme();
    let view = View.assemble(module.form(), ctx);
    let (width, height) = (f64::from(options.width), f64::from(options.height));
    #[allow(clippy::cast_possible_truncation)] // window sizes are far below 2^23
    let _first = view.mounted.build(width as f32, height as f32);
    let widget = view.painter.widget().ok_or("nothing was drawn")?;
    // The decider of this program: the canvas is shown, usable and writable; the module's write port locks what it does not do.
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(widget.canvas().as_ref(), aspect, Ruling::Yes(Allowed));
    }
    let (cx, cy) = (
        f64::from(options.width) / 2.0,
        f64::from(options.height) / 2.0,
    );
    let mut picture = Picture::new(options.width, options.height);
    // Draw a line and an ellipse (the module takes them and the form is read again), then hold a rectangle band, not yet let go.
    picture.steps = vec![
        Step::Tool(ToolName::parse("tool.frame.line")?),
        Step::Press(pixel(cx + 60.0, cy + 40.0)),
        Step::Drag(pixel(cx + 260.0, cy + 130.0)),
        Step::Release(pixel(cx + 260.0, cy + 130.0)),
        Step::Tool(ToolName::parse("tool.frame.ellipse")?),
        Step::Press(pixel(cx + 60.0, cy + 160.0)),
        Step::Drag(pixel(cx + 200.0, cy + 250.0)),
        Step::Release(pixel(cx + 200.0, cy + 250.0)),
        Step::Tool(ToolName::parse("tool.frame.rect")?),
        Step::Press(pixel(cx - 330.0, cy + 160.0)),
        Step::Drag(pixel(cx - 160.0, cy + 250.0)),
    ];
    snapshot(&widget, &picture, std::path::Path::new(path))?;
    println!(
        "wrote {path}; the module serves {} rows",
        module.form().rows.len()
    );
    Ok(())
}

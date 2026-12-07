//! Pattern: Facade – from the form description to the PNG: open the block, step once, draw view and menu.

use std::path::Path;

use blinc_layout::div::div;
use blinc_layout::text::text;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_kernel_components_scene::{
    Engine, STYLES, SceneDescription, SceneHost, SceneView, SceneWords,
};
use fs_kernel_scene_frame::FrameSize;
use image::RgbaImage;

use crate::modules::FakeModules;

pub const SIZE: (u32, u32) = (1280, 720);
const DESCRIPTION: &str = include_str!("../data/cube.toml");

/// `None` where there is no graphics adapter.
pub fn draw(engine: Box<dyn Engine>, menu: bool, keep: Option<&Path>) -> Option<RgbaImage> {
    let modules = FakeModules::default();
    let description = SceneDescription::read(DESCRIPTION).expect("reads");
    let size = FrameSize {
        width: SIZE.0,
        height: SIZE.1,
    };
    let mut host = SceneHost::open(description, &modules, engine, size, 1000);
    for _ in 0..40 {
        host.step(std::time::Duration::from_millis(16), Vec::new());
    }
    assert_eq!(host.problem(), None);
    let view = SceneView::new("scene", host.board(), SceneWords::default());
    let table: toml::Table = DESCRIPTION.parse().expect("toml");
    let name = format!("fs-scene-{}-{menu}.png", std::process::id());
    let scratch = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let path = keep.unwrap_or(&scratch);
    let mut canvas = Canvas::new(SIZE.0, SIZE.1, STYLES);
    canvas.window_styles = true;
    let drawn = draw_to_png(
        &canvas,
        |width, height| {
            let root = div()
                .w(width)
                .h(height)
                .relative()
                .child(view.build(width, height));
            if !menu {
                return root;
            }
            let entries = table["menu"]["entries"].as_array().expect("entries");
            let title = table["menu"]["title"].as_str().expect("title");
            let panel = entries.iter().fold(
                div()
                    .absolute()
                    .left(40.0)
                    .top(40.0)
                    .w(240.0)
                    .p(4.0)
                    .gap(2.0)
                    .flex_col()
                    .rounded(10.0)
                    .bg(blinc_core::Color::rgb(0.96, 0.96, 0.97))
                    .child(text(title).size(22.0).color(blinc_core::Color::BLACK)),
                |panel, entry| panel.child(blinc_cn::button(entry.as_str().expect("text"))),
            );
            root.child(panel)
        },
        || {},
        path,
    );
    match drawn {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            None
        }
        other => {
            other.expect("drawn");
            let picture = image::open(path).expect("png").to_rgba8();
            if keep.is_none() {
                let _ = std::fs::remove_file(path);
            }
            Some(picture)
        }
    }
}

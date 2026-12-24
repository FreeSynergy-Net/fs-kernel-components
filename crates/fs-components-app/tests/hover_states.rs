//! A title of the menu bar and a tool of a toolbar answer the pointer: a ground when it is over them, a stronger one while it is
//! held down; a disabled tool does not answer. Every built-in style, in the scheme of `FS_RENDER_SCHEME` (light when unset).
//!
//! Pattern: none (tests). Needs a graphics adapter; without one the test says so and returns. Pictures stay in `FS_COMP_SHOTS`.
//!
//! Mutants (each must turn the test red):
//! - the hover rule of the menu title or of the tool is dropped -> "no hover ground"
//! - the pressed rule is dropped                               -> "held down looks like hover"
//! - every tool gets the class `fs-tool-live`                  -> "a disabled tool answers the pointer"
#![cfg(feature = "play")]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use blinc_layout::div::div;
use fs_components_app::replay::parse;
use fs_components_app::{AppError, AppWidget, Element, Screen, Surface};
use fs_components_form::hosted_menu::{Menu, MenuEntry};
use fs_components_render::{RenderError, use_style};
use fs_components_styles::StyleId;
use fs_components_widgets::toolbar::{Item, Toolbar};
use image::{Rgba, RgbaImage};

const SIZE: (u32, u32) = (520, 200);
const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";

struct Tools(Toolbar);

impl Surface for Tools {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(div().w(width).h(height).child(self.0.build()))
    }
    fn styles(&self) -> String {
        fs_components_widgets::styles()
    }
}

fn app() -> AppWidget {
    let bar = Toolbar::new(vec![
        Item::button("copy", "Copy"),
        Item::button("paste", "Paste").disabled(),
    ])
    .id("bar");
    let app = AppWidget::new(
        "Title",
        vec![Screen::new("one", "One", Arc::new(Tools(bar)))],
    )
    .expect("one screen");
    let entry = vec![MenuEntry::new("open", "Open")];
    app.set_menus(vec![Menu::new("File", entry)], |_| {})
        .expect("menus");
    app
}

/// The picture after the pointer moved onto `id` (and was pressed there, with `down`). `None` without a graphics adapter.
fn play(app: &AppWidget, id: Option<(&str, bool)>, name: &str) -> Option<RgbaImage> {
    let actions = id.map_or_else(String::new, |(id, down)| {
        let press = if down {
            r#",{"type":"pointerDown","button":0},{"type":"pause","duration":400}"#
        } else {
            r#",{"type":"pause","duration":400}"#
        };
        format!(r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"{id}"}},"x":0,"y":0}}{press}"#)
    });
    let plan = parse(&format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{actions}]}}]}}"#
    ))
    .expect("valid");
    let shots = std::env::var_os("FS_COMP_SHOTS").map(PathBuf::from);
    let dir = shots.clone().unwrap_or_else(|| {
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("hover-{}", std::process::id()))
    });
    std::fs::create_dir_all(&dir).expect("picture folder");
    let path = dir.join(name);
    match app.play(&plan, SIZE.0, SIZE.1, &path) {
        Err(AppError::Picture(RenderError::NoGraphics(why))) => {
            eprintln!("skipped: {why}");
            None
        }
        other => {
            other.expect("played");
            let picture = image::open(&path).expect("picture").to_rgba8();
            if shots.is_none() {
                std::fs::remove_file(&path).expect("removed");
            }
            Some(picture)
        }
    }
}

/// How many pixels differ by more than a step no eye would see.
fn changed(a: &RgbaImage, b: &RgbaImage) -> usize {
    let far = |p: &Rgba<u8>, q: &Rgba<u8>| (0..3).any(|i| p.0[i].abs_diff(q.0[i]) > 6);
    a.pixels()
        .zip(b.pixels())
        .filter(|(p, q)| far(p, q))
        .count()
}

#[test]
fn a_menu_title_and_a_working_tool_show_hover_and_pressed_a_disabled_tool_does_not() {
    let scheme = std::env::var("FS_RENDER_SCHEME").unwrap_or_else(|_| "light".to_owned());
    for style in [
        StyleId::Admin,
        StyleId::Simple,
        StyleId::Apple,
        StyleId::Windows,
        StyleId::Craft,
    ] {
        use_style(Some(style));
        let app = app();
        let file = |what: &str| format!("{}-{scheme}-{what}.png", style.name());
        let Some(rest) = play(&app, None, &file("rest")) else {
            return;
        };
        for (id, what) in [("fs-app-menu-0", "menu"), ("bar-item-copy", "tool")] {
            let over = play(&app, Some((id, false)), &file(&format!("{what}-hover"))).expect("gpu");
            let held =
                play(&app, Some((id, true)), &file(&format!("{what}-pressed"))).expect("gpu");
            assert!(
                changed(&rest, &over) > 100,
                "{style:?} {what}: no hover ground"
            );
            assert!(
                changed(&over, &held) > 100,
                "{style:?} {what}: held down looks like hover"
            );
        }
        let off = play(
            &app,
            Some(("bar-item-paste", false)),
            &file("disabled-hover"),
        )
        .expect("gpu");
        // the tooltip with the reason may open; the ground of the tool itself stays
        assert!(
            changed(&rest, &off) == 0,
            "{style:?}: a disabled tool answers the pointer"
        );
    }
}

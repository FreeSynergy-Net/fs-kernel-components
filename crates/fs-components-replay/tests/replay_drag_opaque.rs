//! The carried card over a board in a surface that runs like a window (Headless: real event loop, pointer events, the host theme):
//! what lies under it does not shine through. Pictures of the card mid-drag, light and dark, under `FS_COMP_SHOTS`.
//!
//! Pattern: none (tests).
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

#[path = "../../fs-components-kanban/tests/board_host/mod.rs"]
mod host;

use std::path::PathBuf;
use std::sync::Arc;

use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_kanban::{BoardBench, Card, Column, Labels, MemoryBoard};
use fs_components_replay::{HeadlessDriver, parse, perform};
use fs_components_styles::StyleId;
use host::{H, W};

const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn board(under: &str) -> BoardBench {
    let carried = "Write the spec";
    let mut todo = Column::new("todo", "To do");
    todo.cards = vec![Card::new("a", carried), Card::new("b", under)];
    let h = Arc::new(MemoryBoard::new(vec![todo, Column::new("done", "Done")]));
    BoardBench::new(h.clone(), Labels::default())
        .events(h)
        .id("B")
        .look(fs_components_fields::Look::new(StyleId::Apple, false))
}

/// The frame mid-drag (card a carried over the middle of card b), and where the carried card is.
fn mid_drag(
    under: &str,
    scheme: ColorScheme,
    name: &str,
) -> Option<(blinc_recorder::CapturedFrame, (f32, f32))> {
    mid_drag_at(under, scheme, name, "B-card-b", 0.0)
}

/// The same, the pointer ending at the centre of `target` plus `dy`.
fn mid_drag_at(
    under: &str,
    scheme: ColorScheme,
    name: &str,
    target: &str,
    dy: f32,
) -> Option<(blinc_recorder::CapturedFrame, (f32, f32))> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(W as u32, H as u32).ok()?;
    ui.theme(
        fs_components_render::host_theme_bundle().with_css(fs_components_kanban::styles()),
        scheme,
    );
    let b = board(under);
    ui.mount(move |_| b.build(W, H));
    ui.settle();
    let actions = format!(
        r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"B-card-a"}},"x":0,"y":0}},{{"type":"pointerDown","button":0}},{{"type":"pointerMove","origin":{{"{ELEMENT}":"B-card-a"}},"x":0,"y":20}},{{"type":"pointerMove","origin":{{"{ELEMENT}":"{target}"}},"x":0,"y":{dy}}},{{"type":"pause","duration":100}}"#
    );
    let body = format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{actions}]}}]}}"#
    );
    {
        let mut driver = HeadlessDriver::new(&mut ui);
        perform(&parse(&body).expect("valid"), &mut driver).expect("played");
    }
    ui.settle();
    let at = ui.centre(&format!("#{target}"));
    let frame = ui.snapshot().expect("frame");
    if let Some(dir) = std::env::var_os("FS_COMP_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        blinc_recorder::ScreenshotExporter::save_png(&frame, dir.join(format!("drag-{name}.png")))
            .unwrap();
    }
    Some((frame, at))
}

fn same_inside(scheme: ColorScheme, tag: &str) {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some((one, (x, y))) = mid_drag("Review", scheme, &format!("{tag}-one")) else {
        return;
    };
    let (two, _) = mid_drag("MMMMMMMMMMMMMMMMMMMM", scheme, &format!("{tag}-two")).unwrap();
    let mut differs = 0;
    let w = one.width as usize;
    for py in (y as usize - 14)..(y as usize + 14) {
        for px in (x as usize - 90)..(x as usize + 90) {
            let i = (py * w + px) * 4;
            if one.data[i..i + 4] != two.data[i..i + 4] {
                differs += 1;
            }
        }
    }
    assert_eq!(
        differs, 0,
        "{differs} pixels of the carried card show what is under it ({tag})"
    );
}

#[test]
fn carried_card_is_opaque_light() {
    same_inside(ColorScheme::Light, "light");
}

#[test]
fn carried_card_is_opaque_dark() {
    same_inside(ColorScheme::Dark, "dark");
}

/// Over the heads of the columns (the text of a head must not lie over the carried card either): pictures only.
#[test]
fn picture_over_the_head() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (scheme, tag) in [(ColorScheme::Light, "light"), (ColorScheme::Dark, "dark")] {
        let _ = mid_drag_at("Review", scheme, &format!("head-{tag}"), "B-card-a", -70.0);
    }
}

/// The board is not at the corner of the window (a menu bar above, a side list left, as in a program): the carried card is still under the pointer.
#[test]
fn the_ghost_is_under_the_pointer_when_the_board_is_offset() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !Headless::available() {
        return;
    }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(W as u32, H as u32).unwrap();
    ui.theme(
        fs_components_render::host_theme_bundle().with_css(fs_components_kanban::styles()),
        ColorScheme::Light,
    );
    let b = board("Review");
    ui.mount(move |_| {
        use blinc_layout::div::div;
        div().flex_col().w(W).h(H).child(div().h(44.0).w(W)).child(
            div()
                .flex_row()
                .child(div().w(220.0).h(100.0))
                .child(b.build(W - 220.0 - 200.0, H - 44.0)),
        )
    });
    ui.settle();
    let actions = format!(
        r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"B-card-a"}},"x":0,"y":0}},{{"type":"pointerDown","button":0}},{{"type":"pointerMove","origin":{{"{ELEMENT}":"B-card-a"}},"x":0,"y":20}},{{"type":"pointerMove","origin":{{"{ELEMENT}":"B-card-b"}},"x":0,"y":0}},{{"type":"pause","duration":100}}"#
    );
    let body = format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{actions}]}}]}}"#
    );
    {
        let mut driver = HeadlessDriver::new(&mut ui);
        perform(&parse(&body).expect("valid"), &mut driver).expect("played");
    }
    ui.settle();
    let (px, py) = ui.centre("#B-card-b");
    let g = ui.centre("#B-ghost");
    if let Some(dir) = std::env::var_os("FS_COMP_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        blinc_recorder::ScreenshotExporter::save_png(
            &ui.snapshot().unwrap(),
            dir.join("offset.png"),
        )
        .unwrap();
    }
    assert!(
        (g.0 - px).abs() < 3.0 && (g.1 - py).abs() < 3.0,
        "the ghost is at {g:?}, the pointer at {:?}",
        (px, py)
    );
}

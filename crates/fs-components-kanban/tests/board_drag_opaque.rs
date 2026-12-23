//! The card carried over a board is opaque in a WINDOW: what lies under it (another card's text) does not shine through.
//!
//! The picture is drawn the way a window draws (Blinc's motion promotion off, `Canvas::without_motion_promotion`), twice: the card
//! under the carried one has another title the second time. Inside the carried card both pictures must be the same, pixel for pixel.
//!
//! Tests: pixel tests. Mutants (each makes it fail): `opacity` below 1 in `.fs-card-ghost`; a background with alpha below 1 for the
//! ghost; the ghost without a layer of its own. Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::Arc;

use board_common::{Rig, column, serial};
use fs_components_kanban::{BoardBench, Labels, MemoryBoard};
use fs_components_render::{Canvas, RenderError, draw_to_png, set_style};
use fs_components_styles::StyleId;

fn board(under: &str) -> MemoryBoard {
    MemoryBoard::new(vec![
        column("todo", "To do", &[("a", "Write the letter")]),
        column("doing", "Doing", &[("d", under)]),
        column("done", "Done", &[]),
    ])
}

/// The board with card `a` carried to the middle of card `d`; its picture as a window draws it, plus the box of the carried card.
fn picture(
    under: &str,
    name: &str,
    look: Option<(StyleId, bool)>,
    dx: f32,
) -> Option<(image::RgbaImage, (f32, f32, f32, f32))> {
    if let Some((id, dark)) = look {
        set_style(id, dark, "");
    }
    let b = board(under);
    let bench = BoardBench::new(Arc::new(b.clone()), Labels::default())
        .events(Arc::new(b))
        .id("B");
    let (ghost_box, ()) = {
        let mut rig = Rig::new(bench.clone(), 1100.0, 640.0);
        let (fx, fy) = rig.centre("B-card-a");
        let (_, _, cw, ch) = rig.bounds("B-card-a");
        let (tx, ty) = rig.centre("B-card-d");
        let tx = tx + dx;
        rig.down(fx, fy);
        for i in 1..=6 {
            let t = i as f32 / 6.0;
            rig.move_to(fx + (tx - fx) * t, fy + (ty - fy) * t);
        }
        rig.frame();
        ((tx - cw / 2.0, ty - ch / 2.0, cw, ch), ())
    };
    let _g = serial();
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fs-board-opaque-{}-{name}.png", std::process::id()));
    let canvas = Canvas::new(1100, 640, fs_components_kanban::styles()).without_motion_promotion();
    let b2 = bench.clone();
    match draw_to_png(&canvas, move |w, h| b2.build(w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            None
        }
        other => {
            other.unwrap();
            let img = image::open(&path).unwrap().to_rgba8();
            if let Some(dir) = std::env::var_os("FS_GHOST_PICTURES") {
                std::fs::copy(
                    &path,
                    std::path::Path::new(&dir).join(format!("{name}.png")),
                )
                .unwrap();
            }
            std::fs::remove_file(&path).unwrap();
            Some((img, ghost_box))
        }
    }
}

/// How many pixels inside the carried card differ between the two pictures (the card under it has another title).
fn shine(look: Option<(StyleId, bool)>, name: &str) -> Option<u32> {
    let (one, (x, y, w, h)) = picture("Call the landlord", &format!("{name}-one"), look, 0.0)?;
    let (two, _) = picture("MMMMMMMM", &format!("{name}-two"), look, 0.0)?;
    // well inside the border and the rounded corners of the carried card
    let mut differs = 0;
    for py in (y + 6.0) as u32..(y + h - 6.0) as u32 {
        for px in (x + 6.0) as u32..(x + w - 6.0) as u32 {
            if one.get_pixel(px, py) != two.get_pixel(px, py) {
                differs += 1;
            }
        }
    }
    Some(differs)
}

/// The carried card over the line between two columns: above and below its title (no text there) it has one colour only, so the line
/// of the cell under it does not shine through. Pixels of the border and the rounded corners are left out.
fn lines_shine(look: Option<(StyleId, bool)>, name: &str) -> Option<u32> {
    let (img, (x, y, w, h)) = picture("Call the landlord", &format!("{name}-line"), look, 162.0)?;
    let inside = *img.get_pixel((x + 10.0) as u32, (y + 6.0) as u32);
    let mut other = 0;
    for py in (y + 6.0) as u32..(y + 14.0) as u32 {
        for px in (x + 10.0) as u32..(x + w - 10.0) as u32 {
            other += u32::from(*img.get_pixel(px, py) != inside);
        }
    }
    let _ = h;
    Some(other)
}

#[test]
fn nothing_under_the_carried_card_shines_through_in_a_window() {
    // one test: the theme is global, the default (no style chosen) goes first, then every style light and dark
    let mut looks = vec![(None, "default".to_owned())];
    for id in StyleId::ALL {
        for dark in [false, true] {
            let name = format!("{}-{}", id.name(), if dark { "dark" } else { "light" });
            looks.push((Some((id, dark)), name));
        }
    }
    for (look, name) in looks {
        let Some(differs) = shine(look, &name) else {
            return;
        };
        assert_eq!(
            differs, 0,
            "{name}: {differs} pixels of the carried card show what is under it"
        );
        let Some(lines) = lines_shine(look, &name) else {
            return;
        };
        assert_eq!(
            lines, 0,
            "{name}: {lines} pixels of the carried card over a line are not its ground"
        );
    }
}

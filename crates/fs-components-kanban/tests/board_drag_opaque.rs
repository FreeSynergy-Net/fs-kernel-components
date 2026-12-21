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
use fs_components_render::{Canvas, RenderError, draw_to_png};

fn board(under: &str) -> MemoryBoard {
    MemoryBoard::new(vec![
        column("todo", "To do", &[("a", "Write the letter")]),
        column("doing", "Doing", &[("d", under)]),
        column("done", "Done", &[]),
    ])
}

/// The board with card `a` carried to the middle of card `d`; its picture as a window draws it, plus the box of the carried card.
fn picture(under: &str, name: &str) -> Option<(image::RgbaImage, (f32, f32, f32, f32))> {
    let b = board(under);
    let bench = BoardBench::new(Arc::new(b.clone()), Labels::default())
        .events(Arc::new(b))
        .id("B");
    let (ghost_box, ()) = {
        let mut rig = Rig::new(bench.clone(), 1100.0, 640.0);
        let (fx, fy) = rig.centre("B-card-a");
        let (_, _, cw, ch) = rig.bounds("B-card-a");
        let (tx, ty) = rig.centre("B-card-d");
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
            std::fs::remove_file(&path).unwrap();
            Some((img, ghost_box))
        }
    }
}

#[test]
fn nothing_under_the_carried_card_shines_through_in_a_window() {
    let Some((one, (x, y, w, h))) = picture("Call the landlord", "one") else {
        return;
    };
    let (two, _) = picture("MMMMMMMMMMMMMMMMMMMM", "two").unwrap();
    // well inside the border and the rounded corners of the carried card
    let (x0, x1) = ((x + 6.0) as u32, (x + w - 6.0) as u32);
    let (y0, y1) = ((y + 6.0) as u32, (y + h - 6.0) as u32);
    let mut differs = 0;
    for py in y0..y1 {
        for px in x0..x1 {
            if one.get_pixel(px, py) != two.get_pixel(px, py) {
                differs += 1;
            }
        }
    }
    assert_eq!(
        differs, 0,
        "{differs} pixels of the carried card show what is under it"
    );
}

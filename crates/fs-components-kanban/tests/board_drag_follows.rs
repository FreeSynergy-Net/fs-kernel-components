//! The layer of the carried card is drawn again on every pointer move while the button is held: two frames at two pointer
//! positions differ (the ghost box follows the pointer, the drop line follows the place), and the ghost is there in both.
//!
//! Tests: the real board in Blinc's tree and router; `Rig::frame` is what a window does between two events (rebuild of live regions,
//! layout). Mutants (each makes it fail): `drag_live.refresh()` left out of `carried_changed`; a layer that is built once.
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::Arc;

use board_common::{Rig, column};
use fs_components_kanban::{BoardBench, Labels, MemoryBoard};

fn rig() -> Rig {
    let b = MemoryBoard::new(vec![
        column(
            "todo",
            "To do",
            &[("a", "Write the letter"), ("b", "Buy stamps")],
        ),
        column("doing", "Doing", &[("d", "Call the landlord")]),
        column("done", "Done", &[]),
    ]);
    let bench = BoardBench::new(Arc::new(b.clone()), Labels::default())
        .events(Arc::new(b))
        .id("B");
    Rig::new(bench, 1100.0, 640.0)
}

fn glide(rig: &mut Rig, from: (f32, f32), to: (f32, f32)) {
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        rig.move_to(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        rig.frame(); // a window draws a frame between two pointer events
    }
    rig.frame();
}

#[test]
fn the_ghost_follows_the_pointer_while_the_button_is_held() {
    let mut rig = rig();
    let start = rig.centre("B-card-a");
    let (d, doing) = (rig.centre("B-card-d"), rig.bounds("B-col-doing"));
    rig.down(start.0, start.1);
    glide(&mut rig, start, d);
    assert!(rig.has("B-ghost"), "no ghost over card d");
    let first = rig.bounds("B-ghost");
    let line = rig.has("B-drop-line").then(|| rig.bounds("B-drop-line"));
    let to = (doing.0 + doing.2 / 2.0, doing.1 + doing.3 - 4.0);
    glide(&mut rig, d, to);
    assert!(rig.has("B-ghost"), "no ghost at the second position");
    let second = rig.bounds("B-ghost");
    assert!(
        (first.0 - second.0).abs() > 1.0 || (first.1 - second.1).abs() > 1.0,
        "ghost did not move: {first:?} -> {second:?}"
    );
    assert!(line.is_some(), "no drop line at the first position");
    rig.up(to.0, to.1);
}

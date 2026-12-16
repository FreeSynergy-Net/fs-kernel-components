//! A dialog higher than the window scrolls its body, and the fields keep off the scroll bar.
//!
//! Tests: layout like a window (the harness of the menus). Mutant: the inner gap of `.fs-ask-scrolled` is dropped -> "under the bar".

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::{nested, rig};
use fs_components_styles::StyleId;

/// The width the scroll bar draws over, with a little air.
const BAR: f32 = 10.0;

#[test]
fn a_scrolled_body_keeps_its_groups_off_the_scroll_bar() {
    let r = rig(nested(), StyleId::Admin, false, (700.0, 300.0));
    let (x, _, width, _) = r.h.bounds("ask-scroll");
    let (group_x, _, group_width, _) = r.h.bounds("ask-g0");
    assert!(group_x >= x - 0.5, "starts inside");
    assert!(
        group_x + group_width <= x + width - BAR,
        "under the bar: {} of {}",
        group_x + group_width,
        x + width
    );
}

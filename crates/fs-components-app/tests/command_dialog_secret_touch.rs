//! The secret entry on a touch screen: the long press that would show the edit menu (Cut, Copy, Paste) is not armed.
//!
//! Own test binary: the touch flag and the long-press timer are process-wide state of the toolkit.

#[path = "secret_common/mod.rs"]
mod secret_common;

use blinc_layout::widgets::text_input::{is_long_press_armed, set_touch_input};
use secret_common::rig;

#[test]
fn a_touch_on_the_secret_entry_arms_no_long_press_menu() {
    let mut r = rig();
    set_touch_input(true);
    r.type_into("ask-f-token-0", "abc");
    r.h.hold_at(r.h.centre("ask-f-token-0"));
    assert!(
        !is_long_press_armed(),
        "a long press would show Cut and Copy"
    );
    r.h.release_at(r.h.centre("ask-f-token-0"));
    set_touch_input(false);
}

/// The scan is not blind: the plain name field DOES arm the timer on a touch.
#[test]
fn a_plain_entry_arms_the_long_press_on_a_touch() {
    let mut r = rig();
    set_touch_input(true);
    r.type_into("ask-f-name-0", "abc");
    r.h.hold_at(r.h.centre("ask-f-name-0"));
    assert!(is_long_press_armed(), "the touch scan must see the timer");
    r.h.release_at(r.h.centre("ask-f-name-0"));
    set_touch_input(false);
}

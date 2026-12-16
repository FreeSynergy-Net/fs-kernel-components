//! The name field of the people form takes no new line: Ctrl+Enter and Shift+Enter are cancelled while it has the keyboard, and the
//! boxes of the field stay as they are.
//!
//! Tests: the real widget driven like a window (`people_common::harness`), no graphics adapter.

#[path = "people_common/mod.rs"]
mod people_common;

use std::sync::Arc;

use blinc_core::events::event_types::KEY_DOWN;
use fs_components_workbenches::people::{PeopleLabels, PeopleWidget};
use people_common::{Book, harness::Harness};

#[test]
fn the_name_field_cancels_new_line_keys_and_keeps_its_size() {
    let book = Arc::new(Book::with(&["ada", "bob"]));
    let mut h = Harness::new(
        PeopleWidget::new(book, PeopleLabels::default()),
        1200.0,
        800.0,
    );
    h.click("edit");
    h.press("field-name");
    assert!(h.type_text("xy"));
    h.frame();
    let before = h.edges("field-name");
    for (shift, ctrl) in [(false, true), (true, false), (false, true), (true, false)] {
        let cancelled = h
            .tree
            .broadcast_key_event_cancellable(KEY_DOWN, 13, shift, ctrl, false, false);
        assert!(cancelled, "shift {shift}, ctrl {ctrl}");
        h.frame();
    }
    assert_eq!(h.edges("field-name"), before);
    assert!(
        !h.tree
            .broadcast_key_event_cancellable(KEY_DOWN, 13, false, false, false, false),
        "Enter alone is left to the field"
    );
}

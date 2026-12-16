//! A single-line field takes no new line: Ctrl+Enter and Shift+Enter are cancelled (nothing is inserted, nothing else reacts), a plain
//! Enter and a letter are not. A many-line field is left alone.
//!
//! Tests: the window's own key broadcast (`broadcast_key_event_cancellable`) over a built field. They need no graphics adapter.
//! Not reproduced here: the grow of the text the people test showed after two presses. The layout boxes and the picture of the field
//! are the same before and after (see the report); this test pins the guard that keeps the press away from the field.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod common;

use std::sync::Arc;

use blinc_core::events::event_types::KEY_DOWN;
use common::{Input, layout, serial};
use fs_components_fields::{FieldInput, KeysAsText, Kind, Look};
use fs_components_styles::StyleId;

const ENTER: u32 = 13;

fn field(kind: Kind) -> (FieldInput, blinc_layout::prelude::RenderTree) {
    let look = Look::new(StyleId::Admin, false);
    let field = FieldInput::new(kind, look, Arc::new(KeysAsText)).name("me");
    let mut tree = layout(field.build(), 600.0, 200.0);
    let id = if kind == Kind::Multiline {
        "me-text"
    } else {
        "me-given"
    };
    Input::new().click(&mut tree, id);
    blinc_layout::widgets::text_input::process_pending_input_focus();
    (field, tree)
}

fn prevented(
    tree: &mut blinc_layout::prelude::RenderTree,
    code: u32,
    shift: bool,
    ctrl: bool,
) -> bool {
    tree.broadcast_key_event_cancellable(KEY_DOWN, code, shift, ctrl, false, false)
}

#[test]
fn ctrl_enter_and_shift_enter_are_cancelled_in_a_one_line_field() {
    let _g = serial();
    let (_field, mut tree) = field(Kind::Name);
    assert!(blinc_layout::widgets::text_input::has_focused_text_input());
    assert!(prevented(&mut tree, ENTER, false, true), "Ctrl+Enter");
    assert!(prevented(&mut tree, ENTER, true, false), "Shift+Enter");
}

#[test]
fn plain_enter_and_letters_are_not_cancelled() {
    let _g = serial();
    let (_field, mut tree) = field(Kind::Name);
    assert!(!prevented(&mut tree, ENTER, false, false), "Enter alone");
    assert!(!prevented(&mut tree, 65, true, false), "Shift+A");
    assert!(!prevented(&mut tree, 65, false, true), "Ctrl+A");
}

#[test]
fn a_many_line_field_keeps_its_new_line_keys() {
    let _g = serial();
    let (_field, mut tree) = field(Kind::Multiline);
    assert!(
        !prevented(&mut tree, ENTER, true, false),
        "Shift+Enter in a text area"
    );
}

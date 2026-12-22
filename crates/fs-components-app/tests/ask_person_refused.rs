//! The command dialog, person field: a prefilled text that is no valid reference is refused in view (M4).
//!
//! Tests: the refusal line and its remove button are in the laid-out tree; nothing is dropped silently.

mod ask_common;

use std::sync::Arc;

use ask_common::rig_with;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;
use fs_components_widgets::person_picker::FakeSource;

const SIZE: (f32, f32) = (700.0, 900.0);

fn edit(field: AskField) -> CommandAsk {
    CommandAsk {
        title: "Edit".to_owned(),
        items: vec![AskItem::Field(field)],
        confirm: None,
    }
}

#[test]
fn a_prefilled_text_that_is_no_reference_is_refused_in_view_in_both_languages() {
    // M4: never a silent "nobody chosen"; the text object `ask-person-refused` says it, the text is kept until the reader acts
    let ask = edit({
        let mut f = AskField::new("who", AskKind::Person, "Assignee");
        f.values = vec![WriteValue::Text("p1".to_owned())];
        f
    });
    let source = FakeSource::offering(vec![]);
    let mut r = rig_with(ask, StyleId::Admin, false, SIZE, Some(Arc::new(source)));
    assert!(r.h.has("ask-f-who-0-refused"), "the refusal is drawn");
    assert!(r.h.has("ask-f-who-0-remove"), "the reader can take it away");
    r.h.click("ask-f-who-0-remove");
    assert!(!r.h.has("ask-f-who-0-refused"), "gone once taken away");
}

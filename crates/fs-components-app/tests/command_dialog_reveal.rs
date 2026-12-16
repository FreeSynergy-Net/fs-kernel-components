//! A refused submit shows where: the first field at fault gets the keyboard and is scrolled into view.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.
//!
//! Mutants (each must turn a test red):
//! - `submit` does not reveal after a problem       -> "the field is not in view" / "the keyboard is elsewhere"
//! - the sheet names a variable nobody sets         -> "no such variable"

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::{Rig, rig};
use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 460.0);

/// Ten text fields, the ones named in `required` must be filled: far higher than the window.
fn long(required: &[usize]) -> CommandAsk {
    let items = (0..10)
        .map(|n| {
            let mut field = AskField::new(&format!("f{n}"), AskKind::Text, &format!("Field {n}"));
            field.required = required.contains(&n);
            AskItem::Field(field)
        })
        .collect();
    CommandAsk {
        title: "Long".to_owned(),
        items,
        confirm: None,
    }
}

/// A dialog in a window whose elements can be asked for their place by id, as in a real window (`blinc_app` sets the registry).
fn window(ask: CommandAsk) -> Rig {
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    let registry = std::sync::Arc::clone(r.h.tree.element_registry());
    blinc_core::BlincContextState::get().set_element_registry(registry);
    r.h.rebuild();
    r
}

/// Is the element inside the visible part of the scrolled body?
fn in_view(r: &Rig, id: &str) -> bool {
    let (_, top, _, height) = r.h.bounds("ask-scroll");
    let (_, y, _, h) = r.h.bounds(id);
    y >= top - 0.5 && y + h <= top + height + 0.5
}

/// "Save", and the frame after it, in which a window gives the keyboard and scrolls (`blinc_app`'s event loop).
fn save(r: &mut Rig) {
    r.h.click("ask-ok");
    blinc_layout::widgets::text_input::process_pending_input_focus();
    r.h.tree.process_pending_scroll_refs();
    r.h.settle();
}

/// Type where the keyboard is, without clicking anywhere.
fn type_here(r: &mut Rig, text: &str) {
    for ch in text.chars() {
        r.h.tree
            .broadcast_text_input_event(ch, false, false, false, false);
        r.h.frame();
    }
}

#[test]
fn a_problem_far_down_is_scrolled_to_and_gets_the_keyboard() {
    let mut r = window(long(&[8]));
    assert!(!in_view(&r, "ask-f-f8"), "it starts below the fold");
    save(&mut r);
    assert!(r.submitted().is_empty(), "nothing is sent");
    assert!(in_view(&r, "ask-f-f8-problem"), "the field is not in view");
    type_here(&mut r, "x");
    save(&mut r);
    let sent = r.submitted();
    assert_eq!(sent.len(), 1, "the keyboard is elsewhere");
    assert_eq!(sent[0][0].name, "f8");
    assert_eq!(sent[0][0].value, WriteValue::Text("x".to_owned()));
}

#[test]
fn of_two_problems_the_first_one_is_shown() {
    let mut r = window(long(&[2, 8]));
    save(&mut r);
    assert!(in_view(&r, "ask-f-f2-problem"));
    assert!(!in_view(&r, "ask-f-f8"));
}

/// Fields inside a group, the body already scrolled away from the one at fault: it comes back.
#[test]
fn a_field_in_a_group_above_the_view_is_brought_back() {
    let mut ask = long(&[1]);
    let items = std::mem::take(&mut ask.items);
    ask.items = vec![AskItem::Group(AskGroup {
        title: "Group".to_owned(),
        hint: None,
        items,
    })];
    let mut r = window(ask);
    let over = r.h.centre("ask-scroll");
    r.h.wheel_at(over, 600.0);
    r.h.settle();
    assert!(!in_view(&r, "ask-g0-f-f1"), "it starts above the fold");
    save(&mut r);
    assert!(
        in_view(&r, "ask-g0-f-f1-problem"),
        "the field is not in view"
    );
}

#[test]
fn the_line_that_names_the_empty_fields_stands_above_the_scrolled_body() {
    let mut r = window(long(&[8]));
    assert!(!r.h.has("ask-general"), "no complaint before a try");
    save(&mut r);
    let (_, line, _, height) = r.h.bounds("ask-general");
    let (_, body, _, _) = r.h.bounds("ask-scroll");
    assert!(
        height > 0.0 && line + height <= body + 0.5,
        "it cannot scroll away"
    );
}

#[test]
fn every_variable_of_the_sheet_is_set_by_the_theme_or_the_style() {
    let r = rig(long(&[]), StyleId::Admin, false, SIZE);
    let theme = blinc_theme::ThemeState::get().to_css_variable_map();
    let style = ask_common::sheet(StyleId::Admin);
    for used in fs_components_app::ASK_STYLES.split("var(--").skip(1) {
        let name = used.split([')', ',']).next().unwrap_or_default();
        assert!(
            theme.contains_key(name) || style.contains(&format!("--{name}:")),
            "no such variable: --{name}"
        );
    }
    drop(r);
}

//! The binding of a canvas to a form: the kit row with a fake form. The form serves the frame kinds `rect`, `ellipse` and `line`
//! as rows; a frame gesture becomes the slot `create` with the six arguments; a refused answer leaves the canvas unchanged; no
//! kinds served means no frame tools.
//!
//! Pattern: Test Double – a fake form side that records every report and answers as told.

mod form_support;
mod support;

use form_support::*;
use fs_components_canvas::tool::{Button, Phase};
use fs_components_canvas::{ToolName, frame_arg, slot};
use fs_components_form::form_read::FormRow;
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use support::{at, yes};

#[test]
fn the_form_feeds_items_links_and_the_served_kinds_with_their_icons() {
    let b = bound(FakeSender::saying(yes), true);
    assert_eq!(b.keys.len(), 2);
    assert_eq!(b.canvas.items().all().len(), 2);
    let tools: Vec<String> = b
        .canvas
        .toolbox()
        .identities()
        .iter()
        .skip(3)
        .map(|i| format!("{} {}", i.name(), i.icon()))
        .collect();
    // rect names its icon, ellipse and line name none: they get the default of the data
    assert_eq!(
        tools,
        [
            "tool.frame.rect draw-rectangle",
            "tool.frame.ellipse draw-polyline",
            "tool.frame.line draw-polyline"
        ]
    );
}

#[test]
fn an_update_renews_the_items_and_a_form_that_does_not_fit_changes_nothing() {
    let b = bound(FakeSender::saying(yes), true);
    let mut next = form(true);
    next.rows.remove(1);
    next.rows[0] = FormRow::of(
        "https://example.org/a",
        &[("x", "5"), ("y", "0"), ("width", "100"), ("height", "50")],
    );
    assert!(b.mounted.refresh_form(next).is_ok());
    assert_eq!(b.canvas.items().all().len(), 1);
    let mut broken = form(true);
    broken
        .rows
        .push(FormRow::of("https://example.org/c", &[("x", "1")]));
    assert!(b.mounted.refresh_form(broken).is_err());
    assert_eq!(b.canvas.items().all().len(), 1, "nothing was taken");
    assert!(
        b.mounted.refresh_form(form(false)).is_err(),
        "other frame kinds mount the canvas again"
    );
}

#[test]
fn a_frame_gesture_sends_create_with_the_six_arguments() {
    let sender = FakeSender::saying(yes);
    let b = bound(sender.clone(), true);
    let _told = b
        .canvas
        .toolbox()
        .activate(&ToolName::parse("tool.frame.ellipse").unwrap());
    let go = |phase, x, y| b.canvas.pointer(phase, Button::Primary, at(x, y));
    assert_eq!(go(Phase::Down, 10.0, 20.0).len(), 0);
    assert_eq!(go(Phase::Drag, 60.0, 90.0).len(), 0);
    let up = go(Phase::Up, 60.0, 90.0);
    assert_eq!(up.len(), 1);
    assert!(matches!(b.canvas.order(&up[0]), Ruling::Yes(_)));
    let seen = sender.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].slot().as_str(), slot::CREATE);
    let text = |name| seen[0].argument(name).map(|v| v.as_text().to_owned());
    assert_eq!(text(frame_arg::KIND).as_deref(), Some("ellipse"));
    assert_eq!(text(frame_arg::RULE).as_deref(), Some("box"));
    assert_eq!(text(frame_arg::X1).as_deref(), Some("10"));
    assert_eq!(text(frame_arg::Y1).as_deref(), Some("20"));
    assert_eq!(text(frame_arg::X2).as_deref(), Some("60"));
    assert_eq!(text(frame_arg::Y2).as_deref(), Some("90"));
    assert_eq!(seen[0].arguments().len(), 6);
}

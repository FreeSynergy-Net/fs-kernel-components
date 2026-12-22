//! The view of the block `canvas` over a fake form and a fake host: it mounts, a frame gesture fires the slot `create` with its six
//! arguments, an accepted call reads the form again, a refused or locked call changes nothing and says why, and a form without frame
//! kinds has no frame tools.
//!
//! Pattern: Test Double – the host's write port records the calls and answers as told.

mod form_view_support;

use form_view_support::{FakeHost, Host, ctx, form, mounted, use_tool};
use fs_components_canvas::tool::{Button, Phase};
use fs_components_canvas::{CanvasCommand, Payload, Slots, ToolName, frame_arg, slot};
use fs_components_canvas_blinc::form_view::{View, WIDGET};
use fs_components_core::form_view::FormView;
use fs_components_form::form_read::FormRow;
use fs_components_form::form_view::DrawCtx;
use fs_components_form::state::HasState;
use fs_components_form::view2d::Offset;
use fs_kernel_decision::{Ruling, Why};
use fs_kernel_types::contract_name::CheckedName;

use std::sync::Arc;

fn at(x: f64, y: f64) -> fs_components_form::view2d::Pixel {
    fs_components_form::view2d::Pixel::new(400.0 + x, 300.0 + y).unwrap()
}

/// Draw a rubber band with the tool `name` and return the one command of the release.
fn draw(canvas: &fs_components_canvas::Canvas, name: &str) -> CanvasCommand {
    use_tool(canvas, name);
    let go = |phase, x, y| canvas.pointer(phase, Button::Primary, at(x, y));
    assert_eq!(go(Phase::Down, 10.0, 120.0), Vec::new());
    assert_eq!(go(Phase::Drag, 60.0, 190.0), Vec::new());
    let mut up = go(Phase::Up, 60.0, 190.0);
    assert_eq!(up.len(), 1);
    up.remove(0)
}

#[test]
fn the_view_is_the_widget_of_the_block() {
    assert_eq!(View.widget(), WIDGET);
    assert_eq!(WIDGET, "fs-components-canvas");
}

#[test]
fn a_form_with_items_links_and_kinds_mounts() {
    let host = FakeHost::new(Host::Allows);
    let (_view, canvas) = mounted(&host, form(true));
    assert_eq!(canvas.items().all().len(), 2);
    let names: Vec<String> = canvas
        .toolbox()
        .names()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        names[3..],
        ["tool.frame.rect", "tool.frame.ellipse", "tool.frame.line"]
    );
}

#[test]
fn a_frame_gesture_fires_create_at_the_host_with_the_six_arguments_and_reads_the_form_again() {
    let host = FakeHost::new(Host::Allows);
    let mut next = form(true);
    next.rows.push(FormRow::of(
        "https://example.org/c",
        &[
            ("x", "10"),
            ("y", "120"),
            ("width", "50"),
            ("height", "70"),
            ("shape", "ellipse"),
        ],
    ));
    *host.next_form.lock().unwrap() = next;
    let (_view, canvas) = mounted(&host, form(true));
    let command = draw(&canvas, "tool.frame.ellipse");
    assert!(matches!(canvas.order(&command), Ruling::Yes(_)));
    let calls = host.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, slot::CREATE);
    assert_eq!(calls[0].1, None);
    let arg = |name: &str| {
        calls[0]
            .2
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(arg(frame_arg::KIND), Some("ellipse"));
    assert_eq!(arg(frame_arg::RULE), Some("box"));
    assert_eq!(arg(frame_arg::X1), Some("10"));
    assert_eq!(arg(frame_arg::Y1), Some("120"));
    assert_eq!(arg(frame_arg::X2), Some("60"));
    assert_eq!(arg(frame_arg::Y2), Some("190"));
    assert_eq!(calls[0].2.len(), 6);
    assert_eq!(canvas.items().all().len(), 3, "the form was read again");
}

#[test]
fn a_write_the_module_refuses_leaves_the_canvas_unchanged_and_says_why() {
    let host = FakeHost::new(Host::Refuses("name-taken"));
    let (_view, canvas) = mounted(&host, form(true));
    let command = draw(&canvas, "tool.frame.rect");
    let Ruling::No(reason) = canvas.order(&command) else {
        panic!("the module refused");
    };
    assert_eq!(reason.code().to_string(), "name-taken");
    assert_eq!(canvas.items().all().len(), 2);
    assert_eq!(host.calls().len(), 1);
}

#[test]
fn a_gesture_the_host_locks_is_no_and_nothing_is_fired() {
    // the host allows moving only: the canvas is usable and writable, but `create` is locked
    let host = FakeHost::new(Host::Only("move"));
    let (_view, canvas) = mounted(&host, form(true));
    let command = draw(&canvas, "tool.frame.rect");
    let Ruling::No(reason) = canvas.order(&command) else {
        panic!("the host locked it");
    };
    let unbound = fs_components_core::form_write::WriteRefused::unbound("create").code;
    assert_eq!(reason.code().to_string(), unbound);
    assert!(host.calls().is_empty(), "a locked control sends nothing");
}

#[test]
fn a_move_names_the_item_as_the_record_and_carries_the_whole_frame() {
    let host = FakeHost::new(Host::Allows);
    let (_view, canvas) = mounted(&host, form(true));
    let key = canvas.items().all()[0].0.clone();
    let command = Slots::standard()
        .command(
            slot::MOVE,
            Payload::Move {
                items: vec![key.clone()],
                by: Offset::new(5.0, 0.0).unwrap(),
            },
        )
        .unwrap();
    assert!(matches!(canvas.order(&command), Ruling::Yes(_)));
    let calls = host.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].0, slot::MOVE);
    assert_eq!(calls[0].1, Some(key.as_text()));
    assert_eq!(calls[0].2.len(), 5);
}

#[test]
fn a_form_without_frame_kinds_has_no_frame_tools() {
    let host = FakeHost::new(Host::Allows);
    let (_view, canvas) = mounted(&host, form(false));
    let names: Vec<String> = canvas
        .toolbox()
        .names()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(names, ["tool.select", "tool.connector", "tool.note"]);
    assert!(
        matches!(
            canvas
                .toolbox()
                .activate(&ToolName::parse("tool.frame.rect").unwrap()),
            Ruling::No(_)
        ),
        "no such tool"
    );
}

#[test]
fn a_form_that_does_not_fit_leaves_an_empty_view_that_draws_and_refreshes_without_failing() {
    let host = FakeHost::new(Host::Allows);
    let mut broken = form(true);
    broken
        .rows
        .push(FormRow::of("https://example.org/c", &[("x", "1")]));
    let ctx: DrawCtx = ctx(&host);
    form_view_support::window();
    let view = View.assemble(broken, ctx);
    let _div = view.mounted.build(800.0, 600.0);
    view.mounted.refresh(form(true));
    assert!(view.painter.widget().is_none(), "nothing was drawn");
    let _ = Arc::clone(&host);
}

#[test]
fn a_host_that_allows_nothing_makes_the_canvas_read_only() {
    let host = FakeHost::new(Host::Locks("no-right"));
    let (_view, canvas) = mounted(&host, form(true));
    let go = |phase, x, y| canvas.pointer(phase, Button::Primary, at(x, y));
    assert_eq!(
        go(Phase::Down, 50.0, 40.0),
        Vec::new(),
        "not usable: nothing answers"
    );
    assert!(matches!(canvas.states().writable(), Ruling::No(_)));
    assert_eq!(host.calls().len(), 0);
}

#[test]
fn a_host_that_allows_create_lets_the_frame_tool_work_and_is_told_again_after_a_reread() {
    let host = FakeHost::new(Host::Only("create"));
    let (view, canvas) = mounted(&host, form(true));
    assert!(matches!(canvas.states().writable(), Ruling::Yes(_)));
    let command = draw(&canvas, "tool.frame.rect");
    assert!(matches!(canvas.order(&command), Ruling::Yes(_)));
    assert_eq!(host.calls().len(), 1);
    view.mounted.refresh(form(true));
    assert!(
        matches!(canvas.states().writable(), Ruling::Yes(_)),
        "told again"
    );
}

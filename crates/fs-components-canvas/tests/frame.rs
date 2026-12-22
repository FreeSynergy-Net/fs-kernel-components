//! The frame tool: rubber band while dragging, ONE `create` command on release, nothing for a click; the owner decides.
//!
//! Pattern: Test Double – a recording owner that declares the frame kinds `rect` (rule box) and `line` (rule segment).

mod support;

use std::sync::Arc;

use fs_components_canvas::tool::{Button, Overlay, Phase};
use fs_components_canvas::{
    Binding, Canvas, CanvasCommand, FrameKind, FrameKindDecl, FrameRule, IconName, Payload, Slots,
    ToolName, frame_arg, slot,
};
use fs_components_form::capability::Told;
use fs_components_form::state::{Allowed, Aspect, HasState};
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use support::{Owner, at, no, view, yes};

/// An owner with frame kinds, answering as `Owner` does.
struct Drawer(Arc<Owner>);

impl Binding for Drawer {
    fn send(&self, command: &CanvasCommand) -> Told {
        self.0.send(command)
    }

    fn frame_kinds(&self) -> Vec<FrameKindDecl> {
        [
            ("rect", FrameRule::Box, "draw-rectangle"),
            ("line", FrameRule::Segment, "draw-line"),
        ]
        .into_iter()
        .map(|(word, rule, icon)| {
            FrameKindDecl::new(FrameKind::parse(word).unwrap(), rule)
                .with_icon(IconName::parse(icon).unwrap())
        })
        .collect()
    }
}

fn canvas(owner: &Arc<Owner>) -> Canvas {
    let canvas = Canvas::new(view(), Arc::new(Drawer(Arc::clone(owner))));
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(&canvas, aspect, Ruling::Yes(Allowed));
    }
    canvas
}

fn use_tool(c: &Canvas, name: &str) {
    let told = c.toolbox().activate(&ToolName::parse(name).unwrap());
    assert!(matches!(told, Ruling::Yes(_)), "{name}");
}

fn gesture(c: &Canvas, from: (f64, f64), to: (f64, f64)) -> Vec<CanvasCommand> {
    let go = |phase, (x, y)| c.pointer(phase, Button::Primary, at(x, y));
    assert_eq!(go(Phase::Down, from), Vec::new());
    assert_eq!(go(Phase::Drag, to), Vec::new());
    go(Phase::Up, to)
}

#[test]
fn the_declared_kinds_become_tools_with_names_from_data_and_icons_from_the_owner() {
    let c = canvas(&Owner::saying(yes));
    let names: Vec<String> = c
        .toolbox()
        .names()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        names,
        [
            "tool.select",
            "tool.connector",
            "tool.note",
            "tool.frame.rect",
            "tool.frame.line"
        ]
    );
    let icons: Vec<String> = c
        .toolbox()
        .identities()
        .iter()
        .skip(3)
        .map(|i| i.icon().to_string())
        .collect();
    assert_eq!(icons, ["draw-rectangle", "draw-line"]);
}

#[test]
fn a_box_kind_shows_a_band_and_sends_one_create_on_release() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    use_tool(&c, "tool.frame.rect");
    let go = |phase, x, y| c.pointer(phase, Button::Primary, at(x, y));
    assert_eq!(go(Phase::Down, 200.0, 200.0), Vec::new());
    assert_eq!(go(Phase::Drag, 260.0, 240.0), Vec::new());
    let Overlay::Frame(band) = c.overlay() else {
        panic!("a frame band")
    };
    assert_eq!(band.rule(), FrameRule::Box);
    let up = go(Phase::Up, 260.0, 240.0);
    assert_eq!(up.len(), 1);
    assert_eq!(up[0].slot().as_str(), slot::CREATE);
    let Payload::Frame(frame) = up[0].payload() else {
        panic!("a frame")
    };
    assert_eq!(frame.kind().as_str(), "rect");
    assert_eq!(frame.rule(), FrameRule::Box);
    assert!((frame.start().x().get() - 200.0).abs() < 1e-9);
    assert!((frame.end().y().get() - 240.0).abs() < 1e-9);
    let b = frame.bounds();
    assert!((b.max().x().get() - 260.0).abs() < 1e-9);
    assert!(matches!(c.overlay(), Overlay::None));
    // the tool changed nothing and nothing was carried out yet
    assert_eq!(owner.count(), 0);
    assert!(matches!(c.order(&up[0]), Ruling::Yes(_)));
    assert_eq!(owner.count(), 1);
}

#[test]
fn a_segment_kind_sends_start_and_end_points() {
    let c = canvas(&Owner::saying(yes));
    use_tool(&c, "tool.frame.line");
    let up = gesture(&c, (200.0, 250.0), (100.0, 150.0));
    let Payload::Frame(frame) = up[0].payload() else {
        panic!("a frame")
    };
    assert_eq!(frame.rule(), FrameRule::Segment);
    // not normalised into a box: the end lies before the start
    assert!(frame.end().x().get() < frame.start().x().get());
    let args = frame.arguments();
    let names: Vec<&str> = args.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names,
        [
            frame_arg::KIND,
            frame_arg::RULE,
            frame_arg::X1,
            frame_arg::Y1,
            frame_arg::X2,
            frame_arg::Y2
        ]
    );
    assert_eq!(args[1].1, "segment");
    assert_eq!(args[2].1, "200");
    assert_eq!(args[5].1, "150");
}

#[test]
fn a_click_without_a_drag_makes_nothing() {
    let c = canvas(&Owner::saying(yes));
    use_tool(&c, "tool.frame.rect");
    let go = |phase| c.pointer(phase, Button::Primary, at(200.0, 200.0));
    assert_eq!(go(Phase::Down), Vec::new());
    assert!(matches!(c.overlay(), Overlay::None));
    assert_eq!(go(Phase::Up), Vec::new());
}

#[test]
fn an_unknown_kind_is_refused_and_a_bad_word_does_not_parse() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    assert!(FrameKind::parse("Not A Word").is_err());
    let ghost = fs_components_canvas::Frame::new(
        FrameRule::Box,
        FrameKind::parse("star").unwrap(),
        support::point(0.0, 0.0),
        support::point(5.0, 5.0),
    );
    let command = Slots::standard()
        .command(slot::CREATE, Payload::Frame(ghost))
        .unwrap();
    assert!(matches!(c.order(&command), Ruling::No(_)));
    assert_eq!(owner.count(), 0);
}

#[test]
fn a_no_from_the_owner_leaves_the_model_unchanged() {
    let owner = Owner::saying(no);
    let c = canvas(&owner);
    use_tool(&c, "tool.frame.rect");
    let before = c.items().all();
    let up = gesture(&c, (10.0, 10.0), (90.0, 70.0));
    assert!(matches!(c.order(&up[0]), Ruling::No(_)));
    assert_eq!(owner.count(), 1);
    assert_eq!(c.items().all(), before);
}

#[test]
fn only_slots_of_the_data_make_commands() {
    let no_create = include_str!("../data/slots.toml").replace("\"create\", ", "");
    assert!(Slots::parse(&no_create).is_err());
    assert!(
        Slots::standard()
            .command(
                "frame",
                Payload::Pan(fs_components_form::view2d::Offset::of(
                    fs_components_form::view2d::Coord::saturating(1.0),
                    fs_components_form::view2d::Coord::saturating(1.0)
                ))
            )
            .is_none()
    );
}

//! The tools: pointer events in, commands out; a tool never changes items.
//!
//! Pattern: Test Double – a recording owner; each test presses, drags and releases and reads the commands.

mod support;

use fs_components_canvas::tool::{Button, Overlay, Phase, Tool, Toolbox};
use fs_components_canvas::{Canvas, CanvasCommand, Payload, Target, ToolName, slot};
use fs_components_form::capability::Done;
use fs_components_form::view2d::Bounds;
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use support::{Owner, at, canvas, key, place, point, yes};

fn press(c: &Canvas, phase: Phase, x: f64, y: f64) -> Vec<CanvasCommand> {
    c.pointer(phase, Button::Primary, at(x, y))
}

fn slots(commands: &[CanvasCommand]) -> Vec<&str> {
    commands.iter().map(|c| c.slot().as_str()).collect()
}

fn select_tool(c: &Canvas) {
    let name = ToolName::parse("tool.select").unwrap();
    assert!(matches!(c.toolbox().activate(&name), Ruling::Yes(_)));
}

#[test]
fn the_toolbox_has_the_three_tools_with_names_and_icon_names_from_data() {
    let toolbox = Toolbox::standard();
    let names: Vec<String> = toolbox.names().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["tool.select", "tool.connector", "tool.note"]);
    let icons: Vec<String> = ["edit-select", "draw-connector", "note"]
        .iter()
        .map(ToString::to_string)
        .collect();
    let mut seen = Vec::new();
    for name in toolbox.names() {
        let _told = toolbox.activate(&name);
        seen.push(toolbox.active().unwrap().icon().to_string());
    }
    assert_eq!(seen, icons);
    let unknown = ToolName::parse("tool.rect").unwrap();
    assert!(matches!(toolbox.activate(&unknown), Ruling::No(_)));
    assert!(Toolbox::empty().active().is_none());
}

#[test]
fn a_click_selects_and_a_drag_moves_but_only_the_owner_changes_items() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    let before = c.items().all();
    // press on b: the select command comes at once
    let down = press(&c, Phase::Down, 350.0, 20.0);
    assert_eq!(slots(&down), [slot::SELECT]);
    for command in &down {
        let _told = c.order(command);
    }
    assert_eq!(c.selected(), vec![Target::Item(key("b"))]);
    assert_eq!(press(&c, Phase::Drag, 360.0, 25.0), Vec::new());
    assert!(matches!(c.overlay(), Overlay::Dragging(_)));
    let up = press(&c, Phase::Up, 380.0, 40.0);
    assert_eq!(slots(&up), [slot::MOVE]);
    // the tool changed nothing; no command was carried out yet
    assert_eq!(c.items().all(), before);
    assert_eq!(owner.count(), 0);
    let Payload::Move { by, items } = up[0].payload() else {
        panic!("a move")
    };
    assert_eq!(items, &vec![key("b")]);
    assert!((by.dx().get() - 30.0).abs() < 1e-9 && (by.dy().get() - 20.0).abs() < 1e-9);
    assert!(matches!(c.order(&up[0]), Ruling::Yes(Done::Changed)));
    assert_eq!(
        c.items().placement(&key("b")),
        Some(place(330.0, 20.0, 100.0, 50.0, 0))
    );
}

#[test]
fn a_drag_of_a_multi_selection_is_move_many() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    let both = Payload::Pick(vec![Target::Item(key("a")), Target::Item(key("b"))]);
    let _told = c.order(
        &fs_components_canvas::Slots::standard()
            .command(slot::SELECT, both)
            .unwrap(),
    );
    assert_eq!(press(&c, Phase::Down, 350.0, 20.0), Vec::new());
    let up = press(&c, Phase::Up, 360.0, 20.0);
    assert_eq!(slots(&up), [slot::MOVE_MANY]);
}

#[test]
fn a_press_that_does_not_travel_is_a_click_not_a_move() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    let _down = press(&c, Phase::Down, 350.0, 20.0);
    assert_eq!(press(&c, Phase::Up, 351.0, 20.0), Vec::new());
}

#[test]
fn the_top_item_is_hit_and_the_corner_of_a_selected_item_is_a_resize_handle() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    // a and c overlap at (10, 10): c is in front
    let down = press(&c, Phase::Down, 10.0, 10.0);
    let Payload::Pick(picked) = down[0].payload() else {
        panic!("a pick")
    };
    assert_eq!(picked, &vec![Target::Item(key("c"))]);
    for command in &down {
        let _told = c.order(command);
    }
    let _up = press(&c, Phase::Up, 10.0, 10.0);
    // the far corner of c is (20, 20): a press near it is the handle
    let grab = press(&c, Phase::Down, 21.0, 21.0);
    assert_eq!(slots(&grab), [slot::SELECT]);
    let _drag = press(&c, Phase::Drag, 41.0, 31.0);
    let up = press(&c, Phase::Up, 41.0, 31.0);
    assert_eq!(slots(&up), [slot::RESIZE]);
    let Payload::Resize { item, by } = up[0].payload() else {
        panic!("a resize")
    };
    assert_eq!(item, &key("c"));
    assert!((by.dx().get() - 20.0).abs() < 1e-9 && (by.dy().get() - 10.0).abs() < 1e-9);
}

#[test]
fn a_band_on_empty_space_selects_within_and_a_click_there_clears() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    assert_eq!(press(&c, Phase::Down, 200.0, 200.0), Vec::new());
    assert!(matches!(c.overlay(), Overlay::Band(_)));
    let _drag = press(&c, Phase::Drag, -20.0, -20.0);
    let up = press(&c, Phase::Up, -20.0, -20.0);
    assert_eq!(slots(&up), [slot::SELECT]);
    let Payload::Within(band) = up[0].payload() else {
        panic!("a band")
    };
    assert_eq!(
        *band,
        Bounds::between(point(200.0, 200.0), point(-20.0, -20.0))
    );
    let _down = press(&c, Phase::Down, 200.0, 200.0);
    let click = press(&c, Phase::Up, 200.0, 200.0);
    assert_eq!(click[0].payload(), &Payload::Pick(Vec::new()));
}

#[test]
fn the_middle_button_pans_by_keeping_the_place_under_the_pointer() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    let middle = |phase, x, y| c.pointer(phase, Button::Middle, at(x, y));
    assert_eq!(middle(Phase::Down, 200.0, 200.0), Vec::new());
    let drag = middle(Phase::Drag, 180.0, 190.0);
    assert_eq!(slots(&drag), [slot::VIEW]);
    let before = fs_components_form::capability::Viewport::view(&c).centre();
    assert!(matches!(c.order(&drag[0]), Ruling::Yes(Done::Changed)));
    let after = fs_components_form::capability::Viewport::view(&c).centre();
    assert!((after.x().get() - before.x().get() - 20.0).abs() < 1e-9);
}

#[test]
fn the_connector_tool_connects_item_to_item_and_nothing_else() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let name = ToolName::parse("tool.connector").unwrap();
    let _told = c.toolbox().activate(&name);
    assert_eq!(press(&c, Phase::Down, 350.0, 20.0), Vec::new());
    assert_eq!(press(&c, Phase::Drag, 200.0, 20.0), Vec::new());
    assert!(matches!(c.overlay(), Overlay::Link { .. }));
    let up = press(&c, Phase::Up, 50.0, 25.0);
    assert_eq!(slots(&up), [slot::CONNECT]);
    assert_eq!(
        up[0].payload(),
        &Payload::Connect {
            from: key("b"),
            to: key("a"),
            ends: fs_components_canvas::Ends::default(),
        }
    );
    // onto itself, or onto nothing: no command
    let _d = press(&c, Phase::Down, 350.0, 20.0);
    assert_eq!(press(&c, Phase::Up, 360.0, 20.0), Vec::new());
    let _d = press(&c, Phase::Down, 350.0, 20.0);
    assert_eq!(press(&c, Phase::Up, 200.0, 200.0), Vec::new());
    assert_eq!(
        fs_components_form::capability::Links::edges(&c).all(),
        Vec::new()
    );
}

#[test]
fn the_note_tool_asks_for_a_note_of_the_size_from_data_and_creates_nothing() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let name = ToolName::parse("tool.note").unwrap();
    let _told = c.toolbox().activate(&name);
    let before = c.items().all();
    let down = press(&c, Phase::Down, 150.0, 150.0);
    assert_eq!(slots(&down), [slot::NOTE]);
    let Payload::Note(place) = down[0].payload() else {
        panic!("a note")
    };
    assert_eq!(place.origin(), point(150.0, 150.0));
    assert!((place.width().get() - 200.0).abs() < 1e-9);
    assert_eq!(c.items().all(), before);
    assert_eq!(press(&c, Phase::Up, 150.0, 150.0), Vec::new());
}

#[test]
fn a_tool_answers_nothing_when_the_toolbox_is_empty() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner).with_toolbox(Toolbox::empty());
    assert_eq!(press(&c, Phase::Down, 10.0, 10.0), Vec::new());
}

#[test]
fn changing_the_tool_drops_a_gesture_under_way() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    select_tool(&c);
    let _down = press(&c, Phase::Down, 200.0, 200.0);
    assert!(matches!(c.overlay(), Overlay::Band(_)));
    let _told = c.toolbox().activate(&ToolName::parse("tool.note").unwrap());
    let _told = c
        .toolbox()
        .activate(&ToolName::parse("tool.select").unwrap());
    assert_eq!(c.overlay(), Overlay::None);
}

#[allow(dead_code)]
fn unused(_: &dyn Tool) {}

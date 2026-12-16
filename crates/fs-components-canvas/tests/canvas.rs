//! The canvas model: kit rows, Told answers, refused orders, data.
//!
//! Pattern: Template Method – the kit rows are form's; this file supplies the handle and the owner's answers.

mod support;

use std::sync::Arc;

use fs_components_canvas::tool::{Button, Phase};
use fs_components_canvas::{
    Canvas, CanvasCommand, CanvasLimits, Direction, NoBinding, Payload, Slots, Stacking, Target,
    slot,
};
use fs_components_form::backdrop::{Drawn, Grid};
use fs_components_form::capability::{Done, Listing};
use fs_components_form::component::Mounted;
use fs_components_form::component::{
    check_capabilities, check_renew, check_switch, check_viewport,
};
use fs_components_form::view2d::{Offset, ViewProblem};
use fs_kernel_decision::Ruling;
use support::{Owner, at, canvas, key, no, place, point, view, yes};

fn command(word: &str, payload: Payload) -> CanvasCommand {
    Slots::standard().command(word, payload).expect("a slot")
}

#[test]
fn the_canvas_passes_the_kit_rows_on_its_handle() {
    let owner = Owner::saying(yes);
    let handle = canvas(&owner);
    assert_eq!(check_viewport(&handle), []);
    assert_eq!(check_capabilities(&handle, &handle.capabilities()), []);
    let other = canvas(&owner);
    let back = canvas(&owner);
    assert_eq!(check_switch(&handle, &other, &back), []);
    let before = Listing::new(vec![key("a"), key("b")]);
    let after = Listing::new(vec![key("b")]);
    assert_eq!(check_renew(&handle, &before, &after), []);
}

#[test]
fn a_canvas_reports_a_viewport_and_links() {
    let owner = Owner::saying(yes);
    let handle = canvas(&owner);
    let reported = handle.capabilities();
    assert!(reported.viewport.is_some() && reported.links.is_some());
}

#[test]
fn the_owner_decides_and_a_refused_move_changes_nothing() {
    let no_owner = Owner::saying(no);
    let c = canvas(&no_owner);
    let by = Offset::new(5.0, 5.0).unwrap();
    let told = c.order(&command(
        slot::MOVE,
        Payload::Move {
            items: vec![key("a")],
            by,
        },
    ));
    assert!(matches!(told, Ruling::No(_)));
    assert_eq!(no_owner.count(), 1);
    assert_eq!(
        c.items().placement(&key("a")),
        Some(place(0.0, 0.0, 100.0, 50.0, 0))
    );

    let yes_owner = Owner::saying(yes);
    let c = canvas(&yes_owner);
    let told = c.order(&command(
        slot::MOVE,
        Payload::Move {
            items: vec![key("a")],
            by,
        },
    ));
    assert!(matches!(told, Ruling::Yes(_)));
    assert_eq!(
        c.items().placement(&key("a")),
        Some(place(5.0, 5.0, 100.0, 50.0, 0))
    );
}

#[test]
fn nobody_owning_the_items_refuses_every_order() {
    let c = Canvas::new(view(), Arc::new(NoBinding));
    let _told = c.renew(vec![(key("a"), place(0.0, 0.0, 10.0, 10.0, 0))], Vec::new());
    let told = c.order(&command(
        slot::ORDER,
        Payload::Order {
            item: key("a"),
            to: Stacking::Front,
        },
    ));
    assert!(matches!(told, Ruling::No(_)));
}

#[test]
fn an_unknown_item_is_refused_before_the_owner_is_asked() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let told = c.order(&command(
        slot::MOVE,
        Payload::Move {
            items: vec![key("zzz")],
            by: Offset::default(),
        },
    ));
    assert!(matches!(told, Ruling::No(_)));
    assert_eq!(owner.count(), 0);
    let told = c.order(&command(
        slot::SELECT,
        Payload::Pick(vec![Target::Item(key("zzz"))]),
    ));
    assert!(matches!(told, Ruling::No(_)));
}

#[test]
fn a_resize_that_leaves_no_size_is_refused() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let by = Offset::new(-500.0, 0.0).unwrap();
    let told = c.order(&command(
        slot::RESIZE,
        Payload::Resize { item: key("a"), by },
    ));
    assert!(matches!(told, Ruling::No(_)));
    assert_eq!(owner.count(), 0);
}

#[test]
fn a_connector_is_its_own_selection_kind_and_a_refusal_takes_it_back() {
    let owner = Owner::saying(no);
    let c = canvas(&owner);
    let connect = command(
        slot::CONNECT,
        Payload::Connect {
            from: key("a"),
            to: key("b"),
            ends: fs_components_canvas::Ends::default(),
        },
    );
    assert!(matches!(c.order(&connect), Ruling::No(_)));
    assert_eq!(
        fs_components_form::capability::Links::edges(&c).all(),
        Vec::new()
    );

    *owner.answer.lock().unwrap() = yes;
    assert!(matches!(c.order(&connect), Ruling::Yes(Done::Changed)));
    let edge = fs_components_form::capability::Links::edges(&c)
        .all()
        .remove(0);
    let told = c.order(&command(
        slot::SELECT,
        Payload::Pick(vec![Target::Connector(edge.clone())]),
    ));
    assert!(matches!(told, Ruling::Yes(_)));
    assert_eq!(c.selected(), vec![Target::Connector(edge)]);
    // a connector is not an item: the tools carry no item
    assert!(
        c.selected()
            .iter()
            .all(|t| matches!(t, Target::Connector(_)))
    );
}

#[test]
fn a_cycle_is_refused_without_asking_the_owner() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let _told = c.order(&command(
        slot::CONNECT,
        Payload::Connect {
            from: key("a"),
            to: key("b"),
            ends: fs_components_canvas::Ends::default(),
        },
    ));
    let asked = owner.count();
    let told = c.order(&command(
        slot::CONNECT,
        Payload::Connect {
            from: key("b"),
            to: key("a"),
            ends: fs_components_canvas::Ends::default(),
        },
    ));
    assert!(matches!(told, Ruling::No(_)));
    assert_eq!(owner.count(), asked);
}

#[test]
fn a_rubber_band_selects_the_items_inside_whole() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let band = fs_components_form::view2d::Bounds::between(point(-10.0, -10.0), point(150.0, 80.0));
    let _told = c.order(&command(slot::SELECT, Payload::Within(band)));
    let picked = c.selected();
    assert!(picked.contains(&Target::Item(key("a"))) && picked.contains(&Target::Item(key("c"))));
    assert!(!picked.contains(&Target::Item(key("b"))));
}

#[test]
fn a_readonly_canvas_makes_no_commands_and_refuses_writes() {
    use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    let _told = HasState::tell(&c, Aspect::Write, Ruling::No(Reason::no_say()));
    let down = c.pointer(Phase::Down, Button::Primary, at(10.0, 10.0));
    assert_eq!(down, Vec::new());
    let told = c.order(&command(
        slot::MOVE,
        Payload::Move {
            items: vec![key("a")],
            by: Offset::default(),
        },
    ));
    assert!(matches!(told, Ruling::No(_)));
    assert_eq!(owner.count(), 0);
    // a view order is not a write
    let pan = command(slot::VIEW, Payload::Pan(Offset::new(1.0, 1.0).unwrap()));
    assert!(matches!(c.order(&pan), Ruling::Yes(_)));
    let _told = HasState::tell(&c, Aspect::Write, Ruling::Yes(Allowed));
    let again = c.pointer(Phase::Down, Button::Primary, at(10.0, 10.0));
    assert_eq!(again.len(), 1);
}

#[test]
fn arrow_keys_move_the_selection_by_the_step_from_data() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    assert_eq!(c.nudge(Direction::Right), Vec::new());
    let _told = c.order(&command(
        slot::SELECT,
        Payload::Pick(vec![Target::Item(key("b"))]),
    ));
    let made = c.nudge(Direction::Right);
    assert_eq!(made.len(), 1);
    let step = CanvasLimits::standard().step().get();
    let Payload::Move { by, .. } = made[0].payload() else {
        panic!("a move")
    };
    assert!((by.dx().get() - step).abs() < 1e-9);
}

#[test]
fn fit_shows_every_item_and_the_backdrop_is_told() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    assert!(matches!(c.fit_all(), Ruling::Yes(_)));
    assert_eq!(c.backdrop_plan(), Drawn::Nothing);
    let _told = c.back_with(Arc::new(Grid::standard()));
    assert!(matches!(c.backdrop_plan(), Drawn::Lines(_)));
}

#[test]
fn slots_and_limits_are_data_and_checked() {
    assert!(
        Slots::standard()
            .command("nonsense", Payload::Pick(Vec::new()))
            .is_none()
    );
    assert!(matches!(
        Slots::parse("x = 1"),
        Err(ViewProblem::BadData(_))
    ));
    let cut = include_str!("../data/slots.toml").replace("\"order\", ", "");
    assert!(matches!(Slots::parse(&cut), Err(ViewProblem::BadData(_))));
    let text = include_str!("../data/canvas.toml");
    assert_eq!(
        CanvasLimits::parse(&text.replace("step = 10.0", "step = 0.0")),
        Err(ViewProblem::NotPositive)
    );
    assert!(matches!(
        CanvasLimits::parse("x = 1"),
        Err(ViewProblem::BadData(_))
    ));
    // a whole number in the file is fine
    assert!(CanvasLimits::parse(&text.replace("step = 10.0", "step = 10")).is_ok());
}

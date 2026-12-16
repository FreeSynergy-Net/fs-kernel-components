//! The draw order: what is drawn on top is found first, notes behind connectors behind items, the selected in front.
//!
//! Pattern: Test Double – a canvas over a recording owner.

mod support;

use fs_components_canvas::{Band, Canvas, Class, Hit, Payload, Target};
use fs_components_form::capability::Edge;
use support::{Owner, canvas, key, place, point, yes};

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: key(from),
        to: key(to),
        kind: fs_components_canvas::CanvasLimits::standard()
            .kind()
            .clone(),
    }
}

// ---- the draw order ----

#[test]
fn a_note_is_drawn_behind_the_items_and_the_selected_item_comes_to_the_front() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    // `a` (0,0 100x50) and `c` (0,0 20x20, layer 1); make `c` a note: it must go BEHIND `a` although its layer is higher.
    c.items().classify(vec![(key("c"), Class::Note)]);
    let order: Vec<_> = c.stacked().into_iter().map(|s| (s.key, s.band)).collect();
    assert_eq!(order[0], (key("c"), Band::Notes));
    assert!(order.contains(&(key("a"), Band::Items)));
    // select the note: it comes to the front (the chosen band) while it is selected
    let _told = c.order(&support_command(Payload::Pick(vec![Target::Item(key(
        "c",
    ))])));
    let order: Vec<_> = c.stacked().into_iter().map(|s| (s.key, s.band)).collect();
    assert_eq!(order.last(), Some(&(key("c"), Band::Chosen)));
}

fn support_command(payload: Payload) -> fs_components_canvas::CanvasCommand {
    let slot = fs_components_canvas::Slots::standard();
    let word = match payload {
        Payload::Pick(_) => fs_components_canvas::slot::SELECT,
        _ => fs_components_canvas::slot::CONNECT,
    };
    slot.command(word, payload).expect("a slot")
}

#[test]
fn what_is_drawn_on_top_is_found_first() {
    let owner = Owner::saying(yes);
    let c = canvas(&owner);
    // `c` (0,0 20x20, layer 1) lies over `a`; as a note it goes behind: the card `a` is found where they overlap
    assert!(matches!(c.found_at(point(10.0, 10.0)), Hit::Item(k) if k == key("c")));
    c.items().classify(vec![(key("c"), Class::Note)]);
    assert!(matches!(c.found_at(point(10.0, 10.0)), Hit::Item(k) if k == key("a")));
    // selected, the note comes to the front and is found first again
    let _told = c.order(&support_command(Payload::Pick(vec![Target::Item(key(
        "c",
    ))])));
    assert!(matches!(c.found_at(point(10.0, 10.0)), Hit::Item(k) if k == key("c")));
}

#[test]
fn a_connector_lies_over_a_note_and_under_an_item() {
    let owner = Owner::saying(yes);
    let c = Canvas::new(support::view(), owner.clone());
    // a note over the middle of a link from `a` to `b`, which also crosses the card `m`
    let _ = c.renew(
        vec![
            (key("a"), place(0.0, 0.0, 100.0, 50.0, 0)),
            (key("b"), place(300.0, 0.0, 100.0, 50.0, 0)),
            (key("n"), place(150.0, 0.0, 60.0, 50.0, 5)),
        ],
        vec![edge("a", "b")],
    );
    c.items().classify(vec![(key("n"), Class::Note)]);
    c.renew_ends(Vec::new());
    // the line passes y=25 across the note: the CONNECTOR is hit there, not the note, because edges lie over notes
    let order = c.stack_order();
    assert!(order.rank(Band::Edges) > order.rank(Band::Notes));
    assert!(order.rank(Band::Edges) < order.rank(Band::Items));
    assert!(matches!(hit_at(&c, 180.0, 25.0), Hit::Connector(_)));
    // away from the line, the note is found
    assert!(matches!(hit_at(&c, 180.0, 5.0), Hit::Item(k) if k == key("n")));
}

fn hit_at(c: &Canvas, x: f64, y: f64) -> Hit {
    c.found_at(point(x, y))
}

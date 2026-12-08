//! The tabs look over a set of named children: the edge table, the look of a word, what the person's keys do, and that no child is
//! drawn while nothing is chosen.
//!
//! Tests: unit tests of the public API over a set kept in memory; no window.

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::div::div;
use common::serial;
use fs_components_widgets::keys::Key;
use fs_components_widgets::named_children::{Edge, Named, NamedChildren, looks, resolve};
use fs_components_widgets::roving::Axis;

#[derive(Debug, Default)]
struct Set {
    names: Mutex<Vec<Named>>,
    chosen: Mutex<Option<String>>,
}

impl NamedChildren for Set {
    fn names(&self) -> Vec<Named> {
        self.names.lock().unwrap().clone()
    }

    fn chosen(&self) -> Option<String> {
        self.chosen.lock().unwrap().clone()
    }

    fn choose(&self, key: Option<&str>) {
        *self.chosen.lock().unwrap() = key.map(str::to_owned);
    }
}

#[test]
fn every_edge_is_a_row_of_the_table_and_top_is_the_default() {
    let rows: Vec<(&str, Axis, bool)> = ["top", "bottom", "left", "right"]
        .iter()
        .map(|w| {
            let e = Edge::named(w).unwrap();
            (e.word(), e.axis(), e.names_first())
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("top", Axis::Horizontal, true),
            ("bottom", Axis::Horizontal, false),
            ("left", Axis::Vertical, true),
            ("right", Axis::Vertical, false),
        ]
    );
    assert_eq!(Edge::default().word(), "top");
    assert_eq!(Edge::named("middle"), None);
}

#[test]
fn an_unknown_look_word_is_drawn_as_tabs_and_is_said() {
    let all = looks();
    assert_eq!(all.keys().collect::<Vec<_>>(), ["tabs"]);
    for word in [None, Some(""), Some("tabs")] {
        let found = resolve(&all, word);
        assert_eq!((found.look.key(), found.unknown), ("tabs", None));
    }
    let typo = resolve(&all, Some("tabz"));
    assert_eq!(typo.look.key(), "tabs");
    assert_eq!(typo.unknown.as_deref(), Some("tabz"));
}

#[test]
fn the_child_of_the_chosen_name_is_drawn_and_none_while_nothing_is_chosen() {
    let _g = serial();
    let set = Arc::new(Set::default());
    *set.names.lock().unwrap() = vec![
        Named::new("a", "Home"),
        Named::new("b", "Work").disabled(),
        Named::new("c", "Club"),
    ];
    let drawn: Mutex<Vec<(String, f32, f32)>> = Mutex::default();
    let panel = |key: &str, w: f32, h: f32| {
        drawn.lock().unwrap().push((key.to_owned(), w, h));
        div()
    };
    let all = looks();
    let left = Edge::named("left").unwrap();
    let mounted = resolve(&all, None).look.mount(set.clone(), left);

    let _ = mounted.build(600.0, 400.0, &panel);
    assert!(drawn.lock().unwrap().is_empty(), "nothing chosen: no child");

    set.choose(Some("a"));
    let _ = mounted.build(600.0, 400.0, &panel);
    assert_eq!(drawn.lock().unwrap()[..], [("a".to_owned(), 420.0, 400.0)]);

    // Down skips the disabled name and the choice goes back to the set
    assert!(mounted.key(Key::Down));
    assert_eq!(set.chosen().as_deref(), Some("c"));

    // a choice that is no name draws no child
    set.choose(Some("gone"));
    drawn.lock().unwrap().clear();
    let _ = mounted.build(600.0, 400.0, &panel);
    assert!(drawn.lock().unwrap().is_empty());
}

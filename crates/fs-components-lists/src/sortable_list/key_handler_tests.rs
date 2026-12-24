//! The one key path of the sortable list: a navigation word steps, an object-action word starts its workflow only while nothing is
//! held, a key the map does not bind is left to the container.
//!
//! Pattern: none (tests).

use std::sync::Arc;
use std::sync::Mutex;

use fs_components_form::key::{Key, KeyEvent};

/// The key of a DOM code (the tests name no key variant: the keys are the map's).
fn press(code: u32) -> KeyEvent {
    KeyEvent::new(Key::from_code(code))
}
/// DOM codes: `Delete`, `ArrowDown`.
const DELETE: u32 = 46;
const DOWN: u32 = 40;
use fs_components_commands::Platform;
use fs_components_form::keymap::{KeyMap, ObjectActions};
use fs_kernel_types::contract_name::CommandWord;

use super::SortableList;
use super::model::{Item, Lane};

#[derive(Default)]
struct Spy(Mutex<Vec<String>>);

impl ObjectActions for Spy {
    fn start(&self, word: &CommandWord) -> bool {
        self.0.lock().unwrap().push(word.to_string());
        true
    }
}

/// The shipped map, with the one change that this kind also handles the object-action word `delete` (what a program that offers it says).
fn map_with_delete() -> Arc<KeyMap> {
    let shipped = include_str!("../../../fs-components-form/data/key-actions.toml");
    let (head, tail) = shipped
        .split_once("[kind.sortable-list]\nhandles = [")
        .expect("the row of the kind");
    let text = format!("{head}[kind.sortable-list]\nhandles = [\"delete\", {tail}");
    Arc::new(KeyMap::from_toml(&text, Platform::Linux).expect("a map"))
}

fn list(spy: &Arc<Spy>) -> SortableList {
    let route = SortableList::standard_keys()
        .with_map(map_with_delete())
        .with_objects(Arc::clone(spy) as _);
    SortableList::new(vec![Lane::new(
        "todo",
        "Todo",
        vec![Item::new("a", "A"), Item::new("b", "B")],
    )])
    .keys(route)
}

#[test]
fn an_object_action_starts_at_rest_and_never_while_an_item_is_held() {
    let spy = Arc::new(Spy::default());
    let list = list(&spy);
    let handler = list.key_handler();
    // an object-action word at rest starts the workflow
    assert!(handler(press(DELETE)));
    assert_eq!(spy.0.lock().unwrap().len(), 1);
    // a navigation word steps the list
    assert!(handler(press(DOWN)));
    // while an item is held the same key starts nothing
    let _ = list.grab("a");
    assert!(list.grabbed().is_some());
    assert!(!handler(press(DELETE)));
    assert_eq!(spy.0.lock().unwrap().len(), 1);
}

#[test]
fn a_list_without_a_route_leaves_every_key_to_the_container() {
    let list = SortableList::new(vec![Lane::new("todo", "Todo", vec![Item::new("a", "A")])]);
    assert!(!list.key_handler()(press(DOWN)));
}

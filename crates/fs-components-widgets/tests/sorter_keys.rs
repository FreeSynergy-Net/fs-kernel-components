//! The key map of the sortable list: optional, replaceable by a person's chords, and Ctrl or Alt are the program's.
//!
//! Pattern: none (tests).

use fs_components_form::keymap::{Chord, KeyMap, Layer};
use fs_components_widgets::SortableList;
use fs_components_widgets::keys::{Key, KeyEvent};

#[test]
fn the_key_map_is_optional_replaceable_and_leaves_ctrl_alone() {
    let map = KeyMap::standard();
    let kind = SortableList::kind();
    let says =
        |map: &KeyMap, e: &KeyEvent| map.word_for(&kind, &Chord::of(e)).map(|w| w.to_string());
    assert_eq!(
        says(&map, &KeyEvent::new(Key::Space)).as_deref(),
        Some("activate")
    );
    assert_eq!(says(&map, &KeyEvent::new(Key::Other(65))), None);
    let mut ctrl = KeyEvent::new(Key::Up);
    ctrl.ctrl = true;
    assert_eq!(
        says(&map, &ctrl),
        None,
        "Ctrl is the program's, not the list's"
    );
    ctrl.ctrl = false;
    ctrl.alt = true;
    assert_eq!(
        says(&map, &ctrl),
        None,
        "Alt is the program's, not the list's"
    );
    let layer = |word: &str| Layer::person(kind.clone(), vec![("J".to_owned(), word.to_owned())]);
    let mine = map.with_layer(layer("move-down")).expect("laid");
    assert_eq!(
        says(&mine, &KeyEvent::new(Key::Other(74))).as_deref(),
        Some("move-down")
    );
    let mine = mine.with_layer(layer("move-up")).expect("laid again");
    assert_eq!(
        says(&mine, &KeyEvent::new(Key::Other(74))).as_deref(),
        Some("move-up")
    );
    assert_eq!(
        says(&mine, &KeyEvent::new(Key::Up)).as_deref(),
        Some("move-up")
    );
}

//! Kit rows of the key map: what the load refuses, what the layers do, and that an object-action word never reaches a widget.
//!
//! Mutants (each must turn a test red; proven 23.12. by a temporary edit, then reverted):
//! - the load accepts a word the vocabulary lacks            -> `an_unknown_word_is_refused`
//! - the load accepts two spellings of one chord             -> `two_words_on_one_chord_are_refused`
//! - a person may bind a chord of the reserved floor         -> `a_person_binding_on_the_floor_is_refused_with_a_code`
//! - a handled word may have no chord                        -> `a_handled_word_without_a_chord_is_refused`
//! - a kind's chord may name a word the kind does not handle -> `a_chord_for_a_word_the_kind_does_not_handle_is_refused`
//! - `route` hands an object-action word to the widget       -> `an_object_action_word_never_reaches_the_widget`

use fs_kernel_types::contract_name::{CheckedName, CommandWord};
use std::sync::Mutex;

use fs_components_commands::Platform;
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::keymap::{
    Acts, Chord, KeyMap, KeyMapError, Layer, Meaning, ObjectActions, PrimaryIs, WidgetKind,
    command, parse_word, word,
};

fn kind(text: &str) -> WidgetKind {
    WidgetKind::parse(text).expect("kind")
}

fn shipped() -> KeyMap {
    KeyMap::shipped(Platform::Linux).expect("the shipped file is accepted")
}

/// A small file around the lines under test.
fn file(default: &str, kind_rows: &str) -> String {
    format!(
        "[primary]\nlinux = \"control\"\nwindows = \"control\"\nmac = \"meta\"\n\
         [words]\nnavigation = [\"move-up\", \"confirm\", \"cancel\"]\nobject-action = [\"delete\"]\n\
         [default]\n{default}\n{kind_rows}"
    )
}

fn press(key: Key) -> KeyEvent {
    KeyEvent::new(key)
}

#[test]
fn the_shipped_file_is_accepted_and_binds_the_defaults() {
    let map = shipped();
    let card = kind("card");
    let word_of = |key| match map.resolve(&card, &press(key)) {
        Meaning::Word(w) | Meaning::Object(w) => w.to_string(),
        Meaning::Free => "free".to_owned(),
    };
    assert_eq!(word_of(Key::Up), "move-up");
    assert_eq!(word_of(Key::Enter), "confirm");
    assert_eq!(word_of(Key::Space), "activate");
    assert_eq!(word_of(Key::Delete), "delete");
    assert_eq!(
        word_of(Key::Backspace),
        "free",
        "the card does not handle delete-back"
    );
}

#[test]
fn every_handler_word_is_a_command_word_and_in_the_data() {
    let map = shipped();
    for name in [
        word::MOVE_UP,
        word::MOVE_DOWN,
        word::MOVE_LEFT,
        word::MOVE_RIGHT,
        word::LINE_START,
        word::LINE_END,
        word::PAGE_UP,
        word::PAGE_DOWN,
        word::CONFIRM,
        word::ACTIVATE,
        word::CANCEL,
        word::DELETE,
        word::DELETE_BACK,
        word::MENU,
        word::CHOOSE,
        word::STEP_UP,
        word::STEP_DOWN,
        word::STEP_LEFT,
        word::STEP_RIGHT,
        word::QUICK_ENTRY,
    ] {
        let parsed = parse_word(name).expect("a command word");
        assert_eq!(command(name), parsed, "{name}");
        assert!(
            map.family_of(&parsed).is_some(),
            "{name} is not in the data"
        );
    }
}

#[test]
fn every_word_of_the_data_is_a_command_word() {
    let map = shipped();
    for (word, _) in map.words() {
        assert_eq!(parse_word(word.as_str()).as_ref(), Ok(word));
    }
}

#[test]
fn a_bad_word_is_refused_when_parsed() {
    for bad in ["Move-Up", "move up", "-up.", "a..b", ".a", "", "up!"] {
        assert!(parse_word(bad).is_err(), "{bad:?}");
    }
    for good in ["move_up", "move-up", "member.add", "1up"] {
        assert!(parse_word(good).is_ok(), "{good:?}");
    }
}

#[test]
fn an_unknown_word_is_refused() {
    let text = file("ArrowUp = \"fly\"", "");
    let err = KeyMap::from_toml(&text, Platform::Linux).expect_err("refused");
    assert_eq!(err.code(), "keymap-unknown-word");
    let kind_row = file("ArrowUp = \"move-up\"", "[kind.k]\nhandles = [\"fly\"]");
    assert!(matches!(
        KeyMap::from_toml(&kind_row, Platform::Linux),
        Err(KeyMapError::UnknownWord(_))
    ));
}

#[test]
fn two_words_on_one_chord_are_refused() {
    // `Primary+S` and `Control+S` are one chord on Linux.
    let text = file(
        "\"Primary+S\" = \"confirm\"\n\"Control+S\" = \"cancel\"",
        "",
    );
    let err = KeyMap::from_toml(&text, Platform::Linux).expect_err("refused");
    assert_eq!(err.code(), "keymap-duplicate-chord");
    // On the Mac they are two chords.
    assert!(KeyMap::from_toml(&text, Platform::Mac).is_ok());
    let in_kind = file(
        "ArrowUp = \"move-up\"",
        "[kind.k]\nhandles = [\"move-up\", \"confirm\"]\n[kind.k.keys]\n\"Shift+Enter\" = \"confirm\"\n\"shift+enter\" = \"move-up\"",
    );
    assert_eq!(
        KeyMap::from_toml(&in_kind, Platform::Linux)
            .expect_err("refused")
            .code(),
        "keymap-duplicate-chord"
    );
}

#[test]
fn a_person_binding_on_the_floor_is_refused_with_a_code() {
    let map = shipped();
    for spelling in ["Tab", "Shift+Tab", "F1", "F6", "F10", "Escape"] {
        let layer = Layer::person(
            kind("card"),
            vec![(spelling.to_owned(), "confirm".to_owned())],
        );
        let err = map.with_layer(layer).expect_err(spelling);
        assert_eq!(err.code(), "keymap-reserved-chord", "{spelling}");
    }
    let free = Layer::person(
        kind("card"),
        vec![("Shift+F6".to_owned(), "confirm".to_owned())],
    );
    assert!(
        map.with_layer(free).is_err(),
        "Shift+F6 is on the floor too"
    );
}

#[test]
fn a_person_layer_wins_over_the_kind_and_the_default() {
    let map = shipped();
    let layer = Layer::person(kind("card"), vec![("J".to_owned(), "move-down".to_owned())]);
    let mine = map.with_layer(layer).expect("laid");
    let chord = Chord::parse("J", PrimaryIs::Control).expect("chord");
    assert_eq!(
        mine.word_for(&kind("card"), &chord)
            .map(|w| w.to_string())
            .as_deref(),
        Some("move-down")
    );
    assert_eq!(
        map.word_for(&kind("card"), &chord),
        None,
        "the shipped map is unchanged"
    );
    // A person's chord for a word the kind does not handle is refused.
    let layer = Layer::person(
        kind("card"),
        vec![("J".to_owned(), "delete-back".to_owned())],
    );
    assert_eq!(
        map.with_layer(layer).expect_err("refused").code(),
        "keymap-not-handled"
    );
}

#[test]
fn a_handled_word_without_a_chord_is_refused() {
    let text = file(
        "ArrowUp = \"move-up\"",
        "[kind.k]\nhandles = [\"move-up\", \"confirm\"]",
    );
    let err = KeyMap::from_toml(&text, Platform::Linux).expect_err("refused");
    assert_eq!(err.code(), "keymap-no-chord");
}

#[test]
fn a_chord_for_a_word_the_kind_does_not_handle_is_refused() {
    let text = file(
        "ArrowUp = \"move-up\"",
        "[kind.k]\nhandles = [\"move-up\"]\n[kind.k.keys]\nEnter = \"confirm\"",
    );
    let err = KeyMap::from_toml(&text, Platform::Linux).expect_err("refused");
    assert_eq!(err.code(), "keymap-not-handled");
}

#[test]
fn a_chord_with_ctrl_or_alt_is_not_bound_by_the_arrows() {
    let map = shipped();
    let mut ctrl = press(Key::Up);
    ctrl.ctrl = true;
    assert_eq!(map.resolve(&kind("sortable-list"), &ctrl), Meaning::Free);
    let mut alt = press(Key::Up);
    alt.alt = true;
    assert_eq!(map.resolve(&kind("sortable-list"), &alt), Meaning::Free);
}

struct Widget(Vec<String>);
impl Acts for Widget {
    fn act(&mut self, word: CommandWord) -> bool {
        self.0.push(word.to_string());
        true
    }
}

#[derive(Default)]
struct Starter(Mutex<Vec<String>>);
impl ObjectActions for Starter {
    fn start(&self, word: &CommandWord) -> bool {
        self.0.lock().expect("lock").push(word.to_string());
        true
    }
}

#[test]
fn an_object_action_word_never_reaches_the_widget() {
    let map = shipped();
    let (mut widget, starter) = (Widget(Vec::new()), Starter::default());
    assert!(map.route(&kind("card"), &press(Key::Delete), &mut widget, &starter));
    assert!(widget.0.is_empty(), "the widget saw: {:?}", widget.0);
    assert_eq!(*starter.0.lock().expect("lock"), ["delete"]);
    assert!(map.route(&kind("card"), &press(Key::Up), &mut widget, &starter));
    assert_eq!(widget.0, ["move-up"]);
}

#[test]
fn a_shipped_file_may_bind_a_key_of_the_floor_to_its_one_word_only() {
    // Escape is `cancel` in the window itself: the shipped file may say so, and nothing else
    let kind_rows = "[kind.k]\nhandles = [\"cancel\"]";
    let same = file("Escape = \"cancel\"", kind_rows);
    assert!(KeyMap::from_toml(&same, Platform::Linux).is_ok());
    let other = file("Escape = \"delete\"", kind_rows);
    let err = KeyMap::from_toml(&other, Platform::Linux).expect_err("refused");
    assert_eq!(err.code(), "keymap-reserved-chord");
    // a floor key missing from the file is fine: the floor works without it
    assert!(KeyMap::from_toml(&file("ArrowUp = \"move-up\"", ""), Platform::Linux).is_ok());
    // in a kind row too
    let in_kind = file(
        "ArrowUp = \"move-up\"",
        "[kind.k]\nhandles = [\"delete\"]\n[kind.k.keys]\nEscape = \"delete\"",
    );
    assert_eq!(
        KeyMap::from_toml(&in_kind, Platform::Linux)
            .expect_err("refused")
            .code(),
        "keymap-reserved-chord"
    );
}

#[test]
fn a_person_layer_may_not_bind_the_floor_even_to_its_own_word() {
    let map = shipped();
    let layer = Layer::person(
        kind("card"),
        vec![("Escape".to_owned(), "cancel".to_owned())],
    );
    assert_eq!(
        map.with_layer(layer).expect_err("refused").code(),
        "keymap-reserved-chord"
    );
}

//! The keys of the card (M3/M4): one table, mode x key; the table itself, then the card through real key events, with the sorter's words
//! as the one keyboard way to move a card.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]
mod card_support;

use fs_kernel_types::contract_name::CommandWord;
use std::sync::{Arc, Mutex};

use card_support::{at, card};
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::keymap::{Chord, KeyMap, command, word};
use fs_components_widgets::card::keys::{Mode, Step, step};
use fs_components_widgets::card::{Card, CardEvents, CardRef, Carry, DropTargets, Outcome, Target};
use fs_components_widgets::refusal::{Refusal, RequestAnswer, accepted, refusal, sentence};

fn k(key: Key) -> KeyEvent {
    KeyEvent::new(key)
}
fn shift_f10() -> KeyEvent {
    let mut e = k(Key::Other(121));
    e.shift = true;
    e
}

fn w(name: &'static str) -> CommandWord {
    command(name)
}

#[test]
fn the_table_mode_by_word() {
    use Step::{Activate, Cancel, Menu, Pass, Refuse, Toggle, Walk};
    let walks = [
        word::MOVE_UP,
        word::MOVE_DOWN,
        word::MOVE_LEFT,
        word::MOVE_RIGHT,
        word::LINE_START,
        word::LINE_END,
        word::PAGE_UP,
        word::PAGE_DOWN,
    ];
    // rest
    assert_eq!(step(Mode::Rest, &w(word::CONFIRM)), Activate);
    assert_eq!(step(Mode::Rest, &w(word::ACTIVATE)), Toggle);
    assert_eq!(step(Mode::Rest, &w(word::MENU)), Menu);
    for name in walks.into_iter().chain([word::CANCEL, word::DELETE]) {
        assert_eq!(step(Mode::Rest, &w(name)), Pass, "{name}");
    }
    // held: the same words as the sorter's
    for name in walks {
        assert_eq!(step(Mode::Held, &w(name)), Walk(w(name)), "{name}");
    }
    assert_eq!(
        step(Mode::Held, &w(word::CONFIRM)),
        Toggle,
        "confirm puts down, it does not open"
    );
    assert_eq!(step(Mode::Held, &w(word::ACTIVATE)), Toggle);
    assert_eq!(step(Mode::Held, &w(word::CANCEL)), Cancel);
    assert_eq!(
        step(Mode::Held, &w(word::MENU)),
        Pass,
        "a held card is not opened"
    );
    // carried by the pointer
    assert_eq!(step(Mode::Carried, &w(word::CANCEL)), Cancel);
    for name in [word::CONFIRM, word::ACTIVATE, word::MOVE_UP, word::MENU] {
        assert_eq!(step(Mode::Carried, &w(name)), Pass, "{name}");
    }
    // locked
    assert_eq!(step(Mode::Locked, &w(word::CONFIRM)), Activate);
    assert_eq!(step(Mode::Locked, &w(word::ACTIVATE)), Refuse);
    assert_eq!(step(Mode::Locked, &w(word::MENU)), Menu);
    assert_eq!(step(Mode::Locked, &w(word::MOVE_UP)), Pass);
}

#[test]
fn the_key_map_says_which_word_a_key_is_to_a_card() {
    let map = KeyMap::standard();
    let kind = Card::kind();
    let says = |e: &KeyEvent| map.word_for(&kind, &Chord::of(e)).map(|w| w.to_string());
    assert_eq!(says(&k(Key::Enter)).as_deref(), Some("confirm"));
    assert_eq!(says(&k(Key::Space)).as_deref(), Some("activate"));
    assert_eq!(says(&shift_f10()).as_deref(), Some("menu"));
    assert_eq!(says(&k(Key::Other(93))).as_deref(), Some("menu"));
    assert_eq!(
        says(&k(Key::Other(121))),
        None,
        "F10 without Shift is the window's"
    );
    assert_eq!(says(&k(Key::Other(65))), None);
    // Ctrl and Alt are never the card's (undo etc. belong to the host)
    for key in [Key::Enter, Key::Space, Key::Escape, Key::Up] {
        let mut e = k(key);
        e.ctrl = true;
        assert_eq!(says(&e), None, "{key:?} with Ctrl");
        e.ctrl = false;
        e.alt = true;
        assert_eq!(says(&e), None, "{key:?} with Alt");
    }
}

#[derive(Default)]
struct Log(Mutex<Vec<String>>);
impl Log {
    fn lines(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}
impl CardEvents for Log {
    fn activate(&self, c: &CardRef) {
        self.0
            .lock()
            .unwrap()
            .push(format!("activate {}", c.iri_text()));
    }
    fn menu(&self, _: &CardRef, _: (f32, f32)) {
        self.0.lock().unwrap().push("menu".into());
    }
    fn dropped(&self, carry: &Carry, to: &Target) -> RequestAnswer {
        self.0
            .lock()
            .unwrap()
            .push(format!("drop {}->{}", carry.from.column, to.column));
        accepted()
    }
    fn changed(&self, _: &CardRef) {
        self.0.lock().unwrap().push("changed".into());
    }
}
struct OnlyDoing;
impl DropTargets for OnlyDoing {
    fn target_at(&self, _: (f32, f32), _: &CardRef) -> Option<Target> {
        None
    }
    fn can_drop(&self, _: &CardRef, to: &Target) -> Result<(), Refusal> {
        if to.column == "doing" {
            Ok(())
        } else {
            Err(refusal("wip", "Doing is the only place."))
        }
    }
}

fn held_card(log: &Arc<Log>) -> Card {
    Card::new("c", card("a"))
        .at(at("todo", None, None))
        .events(log.clone())
        .targets(Arc::new(OnlyDoing))
}

#[test]
fn enter_activates_space_lifts_the_container_walks_enter_puts_down() {
    let log = Arc::new(Log::default());
    let c = held_card(&log);
    assert_eq!(c.key_press(&k(Key::Enter)), Outcome::Activated);
    assert_eq!(
        c.key_press(&k(Key::Up)),
        Outcome::Nothing,
        "the container's key at rest"
    );
    assert_eq!(c.key_press(&k(Key::Space)), Outcome::Lifted);
    assert_eq!(c.mode(), Mode::Held);
    assert_eq!(
        c.key_press(&k(Key::Right)),
        Outcome::Walk(w(word::MOVE_RIGHT))
    );
    c.choose(at("doing", None, None));
    assert_eq!(c.over().unwrap().0, Some(at("doing", None, None)));
    assert!(c.blocked().is_none());
    assert_eq!(c.key_press(&k(Key::Enter)), Outcome::Dropped(accepted()));
    assert_eq!(c.mode(), Mode::Rest);
    assert!(log.lines().contains(&"drop todo->doing".to_owned()));
    assert_eq!(
        log.lines()
            .iter()
            .filter(|l| l.starts_with("activate"))
            .count(),
        1,
        "put down is not an activation"
    );
}

#[test]
fn a_place_that_does_not_take_the_card_is_said_at_once_and_nothing_is_sent() {
    let log = Arc::new(Log::default());
    let c = held_card(&log);
    c.key_press(&k(Key::Space));
    c.choose(at("done", None, None));
    assert_eq!(sentence(&c.blocked().unwrap()), "Doing is the only place.");
    match c.key_press(&k(Key::Space)) {
        Outcome::Refused(r) => assert_eq!(r.code().to_string(), "wip"),
        other => panic!("{other:?}"),
    }
    assert!(
        !log.lines().iter().any(|l| l.starts_with("drop")),
        "no drop reached the owner"
    );
}

#[test]
fn escape_gives_the_hold_up_and_a_locked_card_says_why() {
    let log = Arc::new(Log::default());
    let c = held_card(&log);
    c.key_press(&k(Key::Space));
    assert_eq!(c.key_press(&k(Key::Escape)), Outcome::Back);
    assert_eq!(c.mode(), Mode::Rest);
    assert_eq!(
        c.key_press(&k(Key::Escape)),
        Outcome::Nothing,
        "nothing to give up: the window's Escape"
    );
    let l = Card::new("l", card("b"))
        .events(log.clone())
        .locked(refusal("agent", "An agent is working on it."));
    assert_eq!(l.mode(), Mode::Locked);
    assert_eq!(
        l.key_press(&k(Key::Space)),
        Outcome::Refused(refusal("agent", "An agent is working on it."))
    );
    assert_eq!(l.mode(), Mode::Locked, "not lifted");
    assert_eq!(l.key_press(&k(Key::Enter)), Outcome::Activated);
    assert_eq!(l.key_press(&shift_f10()), Outcome::Menu);
    assert!(log.lines().contains(&"menu".to_owned()));
}

#[test]
fn space_without_targets_lifts_nothing() {
    let log = Arc::new(Log::default());
    let c = Card::new("n", card("n")).events(log.clone());
    assert_eq!(
        c.key_press(&k(Key::Space)),
        Outcome::Nothing,
        "passed on, not the card's"
    );
    assert_eq!(c.mode(), Mode::Rest, "not held");
    assert!(
        !log.lines().iter().any(|l| l.starts_with("drop")),
        "no drop"
    );
    assert_eq!(
        c.key_press(&k(Key::Enter)),
        Outcome::Activated,
        "Enter still activates"
    );
}

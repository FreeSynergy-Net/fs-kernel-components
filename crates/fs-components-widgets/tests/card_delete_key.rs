//! M4 of the key cut: Delete by key on a card starts the SAME bound workflow as the delete button (never a widget handler).
//!
//! Mutants (each must turn a test red; proven 23.12. by a temporary edit, then reverted):
//! - the card handles `delete` itself (a widget-local delete: the word goes to the card's table, not to the object port)
//!   -> `delete_by_key_starts_the_workflow_of_the_delete_button`
//! - the key starts another workflow than the button does                    -> `the_key_and_the_button_start_the_same_workflow`
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]
mod card_support;

use std::sync::{Arc, Mutex, PoisonError};

use card_support::card;
use fs_components_actions::{
    ActionBar, ActionStarter, ActionWords, Outcome as Ran, Start, StartReply,
};
use fs_components_form::key::{Key, KeyEvent};
use fs_components_widgets::card::{Card, Outcome};
use fs_components_widgets::toolbar::actions::ActionRow;
use fs_kernel_interfaces::decision::NeedKey;
use fs_kernel_interfaces::module::RecordId;
use fs_kernel_interfaces::object::{Locked, Offer, Offers, OffersScope, Resolved};
use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
use fs_kernel_types::{BasicValue, CommonSets, Language, LanguageChain, ObjectName, Surroundings};
use fs_kernel_words::common_texts;

fn offer(word: &str, flow: &str) -> Resolved {
    Resolved::Offered(Offer::new(
        CommandWord::parse(word).expect("word"),
        WorkflowName::parse(flow).expect("flow"),
    ))
}

fn bar(delete: Resolved) -> ActionBar {
    let scope = OffersScope::of_record(
        KindName::parse("workflow").expect("kind"),
        RecordId::parse("r1").expect("record"),
    );
    let offers = Offers::from_resolved([offer("update", "object.update.confirmed"), delete]);
    ActionBar::of(scope, &offers, &ActionWords::shipped().expect("words"))
}

fn around() -> Surroundings {
    Surroundings::new(
        LanguageChain::new(vec![Language::parse("en").expect("tag")]),
        CommonSets::default().with(common_texts().expect("texts")),
    )
}

#[derive(Default)]
struct Spy(Mutex<Vec<String>>);

struct Shared(Arc<Spy>);

impl ActionStarter for Shared {
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a> {
        self.0
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(start.workflow().to_string());
        Box::pin(async { Ran::waiting(NeedKey::fixed("person.answer")) })
    }
}

fn row(spy: &Arc<Spy>, delete: Resolved) -> ActionRow {
    ActionRow::new(
        bar(delete),
        &around(),
        Arc::new(Shared(Arc::clone(spy))),
        pollster::block_on,
        |_, _| {},
    )
}

fn started(spy: &Spy) -> Vec<String> {
    spy.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn card_over(row: &ActionRow) -> Card {
    Card::new("c", card("a")).keys(Card::standard_keys().with_objects(row.objects()))
}

#[test]
fn delete_by_key_starts_the_workflow_of_the_delete_button() {
    let spy = Arc::new(Spy::default());
    let row = row(&spy, offer("delete", "object.delete.confirmed"));
    let c = card_over(&row);
    let outcome = c.key_press(&KeyEvent::new(Key::Delete));
    assert!(matches!(outcome, Outcome::Started(_)), "{outcome:?}");
    assert_eq!(started(&spy), ["object.delete.confirmed"]);
}

#[test]
fn the_key_and_the_button_start_the_same_workflow() {
    let by_key = Arc::new(Spy::default());
    let key_row = row(&by_key, offer("delete", "object.delete.confirmed"));
    card_over(&key_row).key_press(&KeyEvent::new(Key::Delete));
    let by_button = Arc::new(Spy::default());
    let button_row = row(&by_button, offer("delete", "object.delete.confirmed"));
    // The toolbar: End goes to the last button (delete), Enter presses it.
    button_row.press(Key::End);
    button_row.press(Key::Enter);
    assert_eq!(started(&by_key), started(&by_button));
    assert_eq!(started(&by_button), ["object.delete.confirmed"]);
}

#[test]
fn a_locked_delete_does_nothing_by_key_too() {
    let spy = Arc::new(Spy::default());
    let locked = Resolved::Locked(Locked::new(
        CommandWord::parse("delete").expect("word"),
        ObjectName::parse("rule.delete.in-use").expect("name"),
    ));
    let row = row(&spy, locked);
    let c = card_over(&row);
    assert_eq!(
        c.key_press(&KeyEvent::new(Key::Delete)),
        Outcome::Started(delete_word())
    );
    assert!(
        started(&spy).is_empty(),
        "the bar refuses a locked word, as it does for the button"
    );
}

fn delete_word() -> fs_kernel_types::contract_name::CommandWord {
    fs_components_form::keymap::command("delete")
}

#[test]
fn a_card_without_an_object_behind_it_ignores_delete() {
    let c = Card::new("c", card("a"));
    assert_eq!(c.key_press(&KeyEvent::new(Key::Delete)), Outcome::Nothing);
}

struct AnyPlace;
impl fs_components_widgets::card::DropTargets for AnyPlace {
    fn target_at(
        &self,
        _: (f32, f32),
        _: &fs_components_widgets::card::CardRef,
    ) -> Option<fs_components_widgets::card::Target> {
        None
    }
    fn can_drop(
        &self,
        _: &fs_components_widgets::card::CardRef,
        _: &fs_components_widgets::card::Target,
    ) -> Result<(), fs_components_widgets::refusal::Refusal> {
        Ok(())
    }
}

/// The drawn card binds `key_handler`; held, Delete starts nothing through it (the element path, not only `key_press`).
#[test]
fn a_held_card_starts_no_delete_through_the_bound_handler() {
    let spy = Arc::new(Spy::default());
    let row = row(&spy, offer("delete", "object.delete.confirmed"));
    let c = card_over(&row).targets(Arc::new(AnyPlace));
    let handler = c.key_handler();
    assert!(handler(KeyEvent::new(Key::Space)), "Space lifts the card");
    assert_eq!(c.mode(), fs_components_widgets::card::Mode::Held);
    assert!(
        !handler(KeyEvent::new(Key::Delete)),
        "Delete is not the held card's"
    );
    assert!(started(&spy).is_empty(), "a held card starts no workflow");
}

/// At rest the same bound handler does start it (the guard is the mode, not the path).
#[test]
fn a_card_at_rest_starts_delete_through_the_bound_handler() {
    let spy = Arc::new(Spy::default());
    let row = row(&spy, offer("delete", "object.delete.confirmed"));
    let c = card_over(&row);
    assert!(c.key_handler()(KeyEvent::new(Key::Delete)));
    assert_eq!(started(&spy), ["object.delete.confirmed"]);
}

/// The element binds the one handler (`key_handler`), never a second key path that skips the mode rule.
#[test]
fn the_element_of_the_card_binds_the_one_key_handler() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/card/view.rs"))
        .expect("view.rs");
    assert!(
        source.contains("key_handler()"),
        "the element binds key_handler"
    );
    assert!(
        !source.contains("bind_words"),
        "no second key path in the element"
    );
}

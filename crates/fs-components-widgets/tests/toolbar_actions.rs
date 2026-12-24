//! The row of action buttons: drawn from the offers by the toolbar; a press starts the workflow of the offer, a locked button says why
//! and does nothing.
//!
//! Mutants (each must turn a test red):
//! - a locked word is pressable or loses its reason -> `a_locked_word_stays_and_says_why_and_a_press_does_nothing`
//! - the press starts another workflow or no workflow -> `enter_starts_the_workflow_of_the_offer_and_the_outcome_is_shown`
//! - an absent word is drawn                           -> `the_items_follow_the_bar_in_order`

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_actions::{ActionBar, ActionStarter, ActionWords, Outcome, Start, StartReply};
use fs_components_form::key::Key;
use fs_components_widgets::toolbar::actions::{ActionRow, items};
use fs_kernel_interfaces::decision::NeedKey;
use fs_kernel_interfaces::module::RecordId;
use fs_kernel_interfaces::object::{Locked, Offer, Offers, OffersScope, Resolved};
use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
use fs_kernel_types::{BasicValue, CommonSets, Language, LanguageChain, ObjectName, Surroundings};
use fs_kernel_words::common_texts;

fn word(text: &str) -> CommandWord {
    CommandWord::parse(text).expect("word")
}

fn offer(text: &str, flow: &str) -> Resolved {
    Resolved::Offered(Offer::new(
        word(text),
        WorkflowName::parse(flow).expect("flow"),
    ))
}

fn bar() -> ActionBar {
    let scope = OffersScope::of_record(
        KindName::parse("workflow").expect("kind"),
        RecordId::parse("r1").expect("record"),
    );
    let offers = Offers::from_resolved([
        offer("create", "object.create.direct"),
        Resolved::Locked(Locked::new(
            word("delete"),
            ObjectName::parse("rule.delete.in-use").expect("name"),
        )),
        Resolved::Absent(word("archive")),
        offer("update", "object.update.confirmed"),
    ]);
    ActionBar::of(scope, &offers, &ActionWords::shipped().expect("words"))
}

fn around(tag: &str) -> Surroundings {
    Surroundings::new(
        LanguageChain::new(vec![Language::parse(tag).expect("tag")]),
        CommonSets::default().with(common_texts().expect("texts")),
    )
}

#[derive(Default)]
struct Spy {
    started: Mutex<Vec<String>>,
}

impl ActionStarter for Spy {
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a> {
        self.started
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(start.workflow().to_string());
        Box::pin(async { Outcome::waiting(NeedKey::fixed("person.answer")) })
    }
}

struct Shared(Arc<Spy>);

impl ActionStarter for Shared {
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a> {
        self.0.start(start)
    }
}

#[test]
fn the_items_follow_the_bar_in_order() {
    let drawn = items(&bar(), &around("en"));
    let labels: Vec<_> = drawn
        .iter()
        .map(|i| (i.key.as_str(), i.label.as_str()))
        .collect();
    assert_eq!(
        labels,
        [("create", "New"), ("update", "Edit"), ("delete", "Delete")]
    );
    let german: Vec<_> = items(&bar(), &around("de"))
        .into_iter()
        .map(|i| i.label)
        .collect();
    assert_eq!(german, ["Neu", "Bearbeiten", "Löschen"]);
}

#[test]
fn a_locked_word_stays_and_says_why_and_a_press_does_nothing() {
    let drawn = items(&bar(), &around("en"));
    let delete = drawn.iter().find(|i| i.key == "delete").expect("delete");
    assert!(delete.disabled && delete.why.is_some());
    assert_eq!(drawn.iter().filter(|i| i.disabled).count(), 1);

    let spy = Arc::new(Spy::default());
    let shown = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&shown);
    let row = ActionRow::new(
        bar(),
        &around("en"),
        Arc::new(Shared(Arc::clone(&spy))),
        pollster::block_on,
        move |w, o| {
            log.lock().unwrap().push((w.to_string(), o));
        },
    );
    // End: the locked button is reachable (it has a reason), Enter does nothing.
    row.press(Key::End);
    row.press(Key::Enter);
    assert!(spy.started.lock().unwrap().is_empty());
    assert!(shown.lock().unwrap().is_empty());
}

#[test]
fn enter_starts_the_workflow_of_the_offer_and_the_outcome_is_shown() {
    let spy = Arc::new(Spy::default());
    let shown = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&shown);
    let row = ActionRow::new(
        bar(),
        &around("en"),
        Arc::new(Shared(Arc::clone(&spy))),
        pollster::block_on,
        move |w, o| {
            log.lock().unwrap().push((w.to_string(), o));
        },
    );
    row.press(Key::Right);
    row.press(Key::Enter);
    assert_eq!(*spy.started.lock().unwrap(), ["object.update.confirmed"]);
    assert_eq!(
        *shown.lock().unwrap(),
        [(
            "update".to_owned(),
            Outcome::waiting(NeedKey::fixed("person.answer"))
        )]
    );
}

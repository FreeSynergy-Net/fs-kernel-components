//! The button row from the offers: absent words never drawn, locked words drawn with the reason, a press starts the workflow
//! the offer names (never a command), a locked press does nothing.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::task::{Context, Poll, Waker};

use fs_components_actions::{
    ActionBar, ActionStarter, ActionWords, ButtonState, Outcome, Start, StartReply,
};
use fs_kernel_interfaces::decision::NeedKey;
use fs_kernel_interfaces::module::{Applied, RecordId, Refusal};
use fs_kernel_interfaces::object::{FakeOffers, Locked, Offer, OffersScope, Resolved};
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
use fs_kernel_words::Readable;

fn word(text: &str) -> CommandWord {
    CommandWord::parse(text).expect("sample word")
}

fn offer(text: &str, flow: &str) -> Resolved {
    Resolved::Offered(Offer::new(
        word(text),
        WorkflowName::parse(flow).expect("sample workflow"),
    ))
}

fn scope() -> OffersScope {
    OffersScope::of_record(
        KindName::parse("workflow").expect("sample kind"),
        RecordId::parse("r1").expect("sample record"),
    )
}

fn source() -> FakeOffers {
    FakeOffers::answering(vec![
        offer("restore", "object.restore.direct"),
        offer("create", "object.create.direct"),
        Resolved::Locked(Locked::new(
            word("delete"),
            ObjectName::parse("rule.delete.in-use").expect("sample name"),
        )),
        Resolved::Absent(word("archive")),
        offer("update", "object.update.direct"),
    ])
}

struct Spy {
    started: RefCell<Vec<Seen>>,
    said: fn() -> Outcome,
}

/// What a start handed over (a start itself is not `Clone`).
struct Seen {
    workflow: WorkflowName,
    on: OffersScope,
    command: CommandWord,
}

fn done() -> Outcome {
    Outcome::done(Applied::default())
}

fn waiting() -> Outcome {
    Outcome::waiting(NeedKey::fixed("person.answer"))
}

impl Default for Spy {
    fn default() -> Self {
        Self::saying(done)
    }
}

impl Spy {
    fn saying(said: fn() -> Outcome) -> Self {
        Self {
            started: RefCell::new(Vec::new()),
            said,
        }
    }
}

impl ActionStarter for Spy {
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a> {
        self.started.borrow_mut().push(Seen {
            workflow: start.workflow().clone(),
            on: start.on().clone(),
            command: start.command().clone(),
        });
        let said = (self.said)();
        Box::pin(async move { said })
    }
}

fn bar(source: &FakeOffers) -> ActionBar {
    let words = ActionWords::shipped().expect("shipped words");
    pollster::block_on(ActionBar::read(source, scope(), &words)).expect("offers")
}

#[test]
fn buttons_stand_in_the_order_of_the_words_file_with_label_and_icon() {
    let bar = bar(&source());
    let drawn: Vec<_> = bar
        .buttons()
        .iter()
        .map(|b| {
            (
                b.word().to_string(),
                b.label().id().to_string(),
                b.icon().to_string(),
            )
        })
        .collect();
    assert_eq!(
        drawn,
        [
            ("create", "common.new", "document-new"),
            ("update", "common.edit", "document-edit"),
            ("delete", "common.delete", "edit-delete"),
            ("restore", "common.restore", "edit-undo"),
        ]
        .map(|(a, b, c)| (a.to_owned(), b.to_owned(), c.to_owned()))
    );
}

#[test]
fn a_locked_word_is_drawn_with_its_reason_and_an_absent_word_is_not() {
    let bar = bar(&source());
    let delete = bar
        .buttons()
        .iter()
        .find(|b| b.word() == &word("delete"))
        .expect("delete is drawn");
    assert!(delete.is_disabled());
    assert_eq!(
        delete.state(),
        &ButtonState::Disabled(ObjectName::parse("rule.delete.in-use").expect("name"))
    );
    assert!(delete.reason().is_some());
    assert!(bar.buttons().iter().all(|b| b.word() != &word("archive")));
    assert_eq!(bar.unlabelled(), []);
}

#[test]
fn a_press_starts_the_workflow_of_the_offer_on_the_scope() {
    let bar = bar(&source());
    let spy = Spy::default();
    let outcome = pollster::block_on(bar.press(&word("update"), &spy));
    assert_eq!(outcome, Some(done()));
    let started = spy.started.borrow();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].workflow.as_str(), "object.update.direct");
    assert_eq!(started[0].on, scope());
    assert_eq!(started[0].command, word("update"));
}

#[test]
fn a_locked_or_missing_word_does_nothing() {
    let bar = bar(&source());
    let spy = Spy::default();
    assert_eq!(pollster::block_on(bar.press(&word("delete"), &spy)), None);
    assert_eq!(pollster::block_on(bar.press(&word("archive"), &spy)), None);
    assert!(spy.started.borrow().is_empty());
}

#[test]
fn a_record_with_no_offers_draws_nothing() {
    let none = FakeOffers::answering(vec![offer("create", "object.create.direct")])
        .hiding(RecordId::parse("r1").expect("sample record"));
    let bar = bar(&none);
    assert!(bar.buttons().is_empty());
    assert_eq!(
        pollster::block_on(bar.press(&word("create"), &Spy::default())),
        None
    );
}

#[test]
fn the_variant_is_the_workflow_the_offer_carries() {
    let confirmed = FakeOffers::answering(vec![offer("delete", "object.delete.approved")]);
    let bar = bar(&confirmed);
    let spy = Spy::default();
    pollster::block_on(bar.press(&word("delete"), &spy));
    assert_eq!(
        spy.started.borrow()[0].workflow.as_str(),
        "object.delete.approved"
    );
}

#[test]
fn a_word_without_a_row_is_not_drawn_but_listed() {
    let odd = FakeOffers::answering(vec![offer("archive", "object.archive.direct")]);
    let bar = bar(&odd);
    assert!(bar.buttons().is_empty());
    assert_eq!(bar.unlabelled(), [word("archive")]);
}

#[test]
fn the_shipped_words_are_a_good_file_and_their_texts_exist_in_english_and_german() {
    use fs_kernel_types::{BasicValue, Language, Lookup, Required, Variants};
    use fs_kernel_words::common_texts;
    let texts = common_texts().expect("common texts");
    let required = Required::new(vec![
        Language::parse("en").expect("tag"),
        Language::parse("de").expect("tag"),
    ]);
    for known in ActionWords::shipped().expect("shipped").all() {
        let Lookup::Found(message) = texts.find(known.label_name()) else {
            panic!("{} is not in the shared set", known.label_name());
        };
        assert!(message.covers(&required).is_complete());
    }
}

#[test]
fn a_words_file_with_a_word_twice_or_a_bad_icon_is_refused() {
    let twice = "[[word]]\nword=\"create\"\nlabel=\"common.new\"\nicon=\"a\"\n[[word]]\nword=\"create\"\nlabel=\"common.new\"\nicon=\"a\"\n";
    assert!(ActionWords::read(twice).is_err());
    let bad = "[[word]]\nword=\"create\"\nlabel=\"common.new\"\nicon=\"Doc New\"\n";
    assert!(ActionWords::read(bad).is_err());
}

/// A start that stays open until the gate is opened.
struct Gated {
    open: Cell<bool>,
    starts: Cell<usize>,
}

impl ActionStarter for Gated {
    fn start<'a>(&'a self, _: &'a Start) -> StartReply<'a> {
        self.starts.set(self.starts.get() + 1);
        Box::pin(std::future::poll_fn(|_| {
            if self.open.get() {
                Poll::Ready(done())
            } else {
                Poll::Pending
            }
        }))
    }
}

#[test]
fn a_second_press_while_a_run_is_pending_starts_nothing() {
    let bar = bar(&source());
    let gated = Gated {
        open: Cell::new(false),
        starts: Cell::new(0),
    };
    let mut cx = Context::from_waker(Waker::noop());
    let create = word("create");
    let mut first = std::pin::pin!(bar.press(&create, &gated));
    assert!(first.as_mut().poll(&mut cx).is_pending());
    assert!(bar.is_pending());
    assert_eq!(pollster::block_on(bar.press(&word("update"), &gated)), None);
    assert_eq!(gated.starts.get(), 1);
    gated.open.set(true);
    assert!(matches!(
        first.as_mut().poll(&mut cx),
        Poll::Ready(Some(Outcome::Done { .. }))
    ));
    assert!(!bar.is_pending());
    // Free again: the next press starts.
    assert!(pollster::block_on(bar.press(&word("update"), &gated)).is_some());
    assert_eq!(gated.starts.get(), 2);
}

#[test]
fn a_dropped_run_frees_the_bar() {
    let bar = bar(&source());
    let gated = Gated {
        open: Cell::new(false),
        starts: Cell::new(0),
    };
    let mut cx = Context::from_waker(Waker::noop());
    let create = word("create");
    {
        let mut first = std::pin::pin!(bar.press(&create, &gated));
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(bar.is_pending());
    }
    assert!(!bar.is_pending());
}

#[test]
fn a_refusal_shows_the_reason_of_the_door_and_waiting_is_a_pause_for_a_person() {
    let bar = bar(&source());
    let refused = Spy::saying(|| Outcome::refused(Refusal::forbidden("delete.not-allowed")));
    assert_eq!(
        pollster::block_on(bar.press(&word("update"), &refused)),
        Some(Outcome::refused(Refusal::forbidden("delete.not-allowed")))
    );
    assert!(!bar.is_pending(), "a refusal ends the run");
    let paused = Spy::saying(waiting);
    assert_eq!(
        pollster::block_on(bar.press(&word("update"), &paused)),
        Some(waiting())
    );
    assert!(!bar.is_pending(), "a pause for a person is not a busy run");
}

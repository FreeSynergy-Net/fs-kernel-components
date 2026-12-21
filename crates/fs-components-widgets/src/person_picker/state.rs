//! The state of the picker: the query, the answer of the source for it, who is chosen.
//!
//! Pattern: State machine, no Blinc. The state holds the source's answer for the CURRENT query and drops it with the next;
//! what is chosen is a list of [`PersonRef`]s and nothing else, so a name cannot be copied into it (the type has no room).

use std::sync::Arc;

use fs_components_form::capability::{Candidates, Pick, Picks};
use fs_components_form::component::ItemKey;
use fs_types::value_kind::Written;
use fs_types::{BasicValue, Page, PageCursor, Reference};

use super::model::{CandidatePage, Outcome, PersonRef, PickerError, Refusal, Selection};
use super::source::CandidateSource;

/// How a person's opaque reference is written as the IRI of an [`ItemKey`] (the id after it, as given).
const PERSON_IRI: &str = "urn:fs-person:";

/// The item of `person`; none for an id that is no valid IRI tail.
fn item_of(person: &PersonRef) -> Option<ItemKey> {
    Reference::parse(&format!("{PERSON_IRI}{}", person.as_str()))
        .ok()
        .map(ItemKey::Record)
}

/// The person of `item`, if it is one written by [`item_of`].
fn person_of(item: &ItemKey) -> Option<PersonRef> {
    match item {
        ItemKey::Record(record) => record
            .canonical()
            .strip_prefix(PERSON_IRI)
            .map(PersonRef::new),
        ItemKey::Choice(_) => None,
    }
}

/// Pattern: Adapter – a [`CandidateSource`] as the `Candidates` of the capability `ChoosesFrom`. It answers from what the source
/// has now: "not there yet" and a failure are an empty page (the picker draws those states from its own `Phase`).
struct PeopleCandidates {
    source: Arc<dyn CandidateSource>,
    limit: usize,
}

impl Candidates for PeopleCandidates {
    fn find(&self, typed: &Written, _from: Option<&PageCursor>) -> Page<ItemKey> {
        let found = self
            .source
            .search(typed.as_str(), self.limit)
            .ok()
            .flatten()
            .map(|page| page.items)
            .unwrap_or_default();
        Page {
            items: found.iter().filter_map(|c| item_of(&c.reference)).collect(),
            next: None,
        }
    }
}

/// What the list shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The source has not answered yet.
    Loading,
    /// The source answered.
    Ready(CandidatePage),
    /// The source could not answer.
    Failed(PickerError),
}

/// A line the person must see below the list, from "assign to me".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The source knows no own card.
    NoMe,
    /// The source failed.
    Error(PickerError),
}

/// Query, answer, choice and cursor.
///
/// What is chosen and what was typed are kept by the [`Picks`] of the capability `ChoosesFrom` (the same state every chooser has).
pub struct Picking {
    pub(super) source: Arc<dyn CandidateSource>,
    pub(super) picks: Picks,
    /// What `picks` holds, read back as people and text after every step (the accessors hand out borrows).
    pub(super) people: Vec<PersonRef>,
    pub(super) typed: String,
    pub(super) phase: Phase,
    pub(super) cursor: Option<PersonRef>,
    pub(super) selection: Selection,
    pub(super) require_choice: bool,
    pub(super) limit: usize,
    pub(super) notice: Option<Notice>,
}

/// A copy keeps what is chosen and typed (the state of the capability is carried over, not shared), as the derived `Clone` did.
impl Clone for Picking {
    fn clone(&self) -> Self {
        let picks = Picks::new(
            self.picks.pick(),
            Arc::new(PeopleCandidates {
                source: Arc::clone(&self.source),
                limit: self.limit,
            }),
        );
        let _told = picks.take_over(&self.picks.keep());
        Self {
            source: Arc::clone(&self.source),
            picks,
            people: self.people.clone(),
            typed: self.typed.clone(),
            phase: self.phase.clone(),
            cursor: self.cursor.clone(),
            selection: self.selection,
            require_choice: self.require_choice,
            limit: self.limit,
            notice: self.notice.clone(),
        }
    }
}

impl Picking {
    /// A picker over `source`: asks it at once for the first candidates.
    pub fn new(source: Arc<dyn CandidateSource>, limit: usize) -> Self {
        let limit = limit.clamp(1, 50);
        let picks = Picks::new(
            Pick::Many,
            Arc::new(PeopleCandidates {
                source: Arc::clone(&source),
                limit,
            }),
        );
        let mut me = Self {
            source,
            picks,
            people: Vec::new(),
            typed: String::new(),
            phase: Phase::Loading,
            cursor: None,
            selection: Selection::Multiple,
            require_choice: false,
            limit,
            notice: None,
        };
        me.ask();
        me
    }

    fn ask(&mut self) {
        self.phase = match self.source.search(&self.typed, self.limit) {
            Ok(None) => Phase::Loading,
            Ok(Some(page)) => Phase::Ready(page),
            Err(e) => Phase::Failed(e),
        };
    }

    /// Start with these people chosen (kept as given, in order, without doubles).
    pub fn choose(&mut self, people: Vec<PersonRef>) {
        for item in people.into_iter().filter_map(|person| item_of(&person)) {
            let _told = self.picks.choose(&item);
            if self.selection == Selection::Single && !self.picks.chosen().0.is_empty() {
                break;
            }
        }
        self.sync();
    }

    /// One person or several.
    pub fn set_selection(&mut self, selection: Selection) {
        self.selection = selection;
        self.picks.set_pick(match selection {
            Selection::Single => Pick::One,
            Selection::Multiple => Pick::Many,
        });
        self.sync();
    }

    /// Confirm only with somebody chosen.
    pub fn require_choice(&mut self, require: bool) {
        self.require_choice = require;
    }

    /// What the list shows now.
    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The text typed.
    pub fn query(&self) -> &str {
        &self.typed
    }

    /// The people chosen, in order.
    pub fn chosen(&self) -> &[PersonRef] {
        &self.people
    }

    /// Read what `picks` holds back into the borrows of [`Picking::chosen`] and [`Picking::query`].
    fn sync(&mut self) {
        self.people = self.picks.chosen().0.iter().filter_map(person_of).collect();
        self.picks.typed().as_str().clone_into(&mut self.typed);
    }

    /// The line from "assign to me", if there is one.
    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    /// The references of the rows shown (none while loading or failed).
    pub fn rows(&self) -> Vec<&PersonRef> {
        match &self.phase {
            Phase::Ready(page) => page.items.iter().map(|c| &c.reference).collect(),
            _ => Vec::new(),
        }
    }

    /// The row under the cursor (a shown row; the first if the cursor is not on one).
    pub fn cursor(&self) -> Option<&PersonRef> {
        let rows = self.rows();
        self.cursor
            .as_ref()
            .and_then(|c| rows.iter().copied().find(|r| *r == c))
            .or_else(|| rows.first().copied())
    }

    /// Ask the source again for the current query (the program calls this when a pending answer arrived).
    pub fn refresh(&mut self) -> Outcome {
        self.ask();
        Outcome::Changed
    }

    /// Narrow the list: a new query, a new ask.
    pub fn set_query(&mut self, text: &str) -> Outcome {
        let _told = self.picks.narrow(&Written::new(text));
        self.sync();
        self.notice = None;
        self.ask();
        Outcome::Changed
    }

    /// Choose or unchoose. A person who is chosen but not among the rows (an earlier choice, "assign to me") can be taken away.
    pub fn toggle(&mut self, person: &PersonRef) -> Outcome {
        let held = self.people.contains(person);
        let shown = self.rows().contains(&person);
        self.notice = None;
        let Some(item) = item_of(person) else {
            return Outcome::Refused(Refusal::NoSuchCandidate);
        };
        match (held, shown) {
            (true, _) => {
                let _told = self.picks.unchoose(&item);
            }
            // choosing in one-mode replaces the choice: that rule lives in the state
            (false, true) => {
                let _told = self.picks.choose(&item);
            }
            (false, false) => return Outcome::Refused(Refusal::NoSuchCandidate),
        }
        self.sync();
        if shown {
            self.cursor = Some(person.clone());
        }
        Outcome::Changed
    }

    /// "Assign to me": the source's own reference is chosen (in single mode it replaces the choice). No own card: the notice
    /// says so; a failing source: the notice shows its error. Never silent.
    pub fn choose_me(&mut self) -> Outcome {
        match self.source.me() {
            Ok(Some(me)) => {
                self.notice = None;
                match item_of(&me) {
                    Some(item) => {
                        let _told = self.picks.choose(&item);
                        self.sync();
                        Outcome::Changed
                    }
                    None => Outcome::Refused(Refusal::NoMe),
                }
            }
            Ok(None) => {
                self.notice = Some(Notice::NoMe);
                Outcome::Refused(Refusal::NoMe)
            }
            Err(e) => {
                self.notice = Some(Notice::Error(e));
                Outcome::Refused(Refusal::SourceFailed)
            }
        }
    }

    /// Move the cursor over the rows.
    pub fn move_cursor(&mut self, delta: isize) -> Outcome {
        let rows = self.rows();
        if rows.is_empty() {
            return Outcome::Refused(match self.phase {
                Phase::Ready(_) => Refusal::Empty,
                _ => Refusal::NotReady,
            });
        }
        let now = self
            .cursor()
            .and_then(|c| rows.iter().position(|r| *r == c))
            .unwrap_or(0);
        let to = now.saturating_add_signed(delta).min(rows.len() - 1);
        self.cursor = Some(rows[to].clone());
        Outcome::Changed
    }

    /// Done: the references chosen, also those the query hides.
    pub fn confirm(&self) -> Outcome {
        if self.require_choice && self.people.is_empty() {
            return Outcome::Refused(Refusal::NothingChosen);
        }
        Outcome::Confirmed(self.people.clone())
    }
}

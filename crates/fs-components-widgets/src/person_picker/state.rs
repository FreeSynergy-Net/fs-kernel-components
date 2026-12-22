//! The state of the picker: the query, the answer of the source for it, who is chosen.
//!
//! Pattern: State machine, no Blinc. The state holds the source's answer for the CURRENT query and drops it with the next;
//! what is chosen is a list of `fs_kernel_types::PersonRef`s and nothing else, so a name cannot be copied into it (the type has no room).

use std::sync::Arc;

use fs_components_form::capability::{Pick, Picks};
use fs_components_form::component::ItemKey;
use fs_kernel_types::value_kind::Written;
use fs_kernel_types::{BasicValue, PersonRef};

use super::model::{Outcome, Refusal, Selection};
use super::phase::{Notice, PeopleCandidates, Phase, id_text_of, item_of};
use super::source::CandidateSource;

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
    /// Every person seen (offered, chosen by the caller, own): an item holds only the id, this gives back the whole reference.
    pub(super) known: Vec<PersonRef>,
    pub(super) selection: Selection,
    pub(super) require_choice: bool,
    pub(super) limit: usize,
    pub(super) notice: Option<Notice>,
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
            known: Vec::new(),
            selection: Selection::Multiple,
            require_choice: false,
            limit,
            notice: None,
        };
        me.ask();
        me
    }

    pub(super) fn ask(&mut self) {
        self.phase = match self.source.offers(&self.typed, self.limit) {
            Ok(None) => Phase::Loading,
            Ok(Some(page)) => {
                for offer in &page.items {
                    self.remember(&offer.person);
                }
                Phase::Offered(page)
            }
            Err(e) => Phase::Failed(e),
        };
    }

    /// Keep `person` so an item can be turned back into the whole reference.
    pub(super) fn remember(&mut self, person: &PersonRef) {
        if !self.known.contains(person) {
            self.known.push(person.clone());
        }
    }

    /// The person an item was written from, if it was seen.
    fn person_of(&self, item: &ItemKey) -> Option<PersonRef> {
        let text = id_text_of(item)?;
        self.known
            .iter()
            .find(|p| p.id.canonical() == text)
            .cloned()
    }

    /// Start with these people chosen (kept as given, in order, without doubles).
    pub fn choose_people(&mut self, people: Vec<PersonRef>) {
        let mut items = Vec::with_capacity(people.len());
        for person in people {
            items.extend(item_of(&person));
            self.remember(&person);
        }
        for item in items {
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
    pub fn chosen_people(&self) -> &[PersonRef] {
        &self.people
    }

    /// Read what `picks` holds back into the borrows of [`Picking::chosen`] and [`Picking::query`].
    fn sync(&mut self) {
        self.people = self
            .picks
            .chosen()
            .0
            .iter()
            .filter_map(|item| self.person_of(item))
            .collect();
        self.picks.typed().as_str().clone_into(&mut self.typed);
    }

    /// The line from "assign to me", if there is one.
    pub fn notice(&self) -> Option<&Notice> {
        self.notice.as_ref()
    }

    /// The references of the rows shown (none while loading or failed).
    pub fn person_rows(&self) -> Vec<&PersonRef> {
        match &self.phase {
            Phase::Offered(page) => page.items.iter().map(|c| &c.person).collect(),
            _ => Vec::new(),
        }
    }

    /// The row under the cursor (a shown row; the first if the cursor is not on one).
    pub fn person_cursor(&self) -> Option<&PersonRef> {
        let rows = self.person_rows();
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
    pub fn toggle_person(&mut self, person: &PersonRef) -> Outcome {
        let held = self.people.contains(person);
        let shown = self.person_rows().contains(&person);
        self.notice = None;
        self.remember(person);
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
        match self.source.own_person() {
            Ok(Some(me)) => {
                self.notice = None;
                self.remember(&me);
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
        let rows = self.person_rows();
        if rows.is_empty() {
            return Outcome::Refused(match self.phase {
                Phase::Offered(_) => Refusal::Empty,
                _ => Refusal::NotReady,
            });
        }
        let now = self
            .person_cursor()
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
        Outcome::ConfirmedPeople(self.people.clone())
    }
}

//! What the picker's state is made of besides itself: the offered items, the phase of the list and the line below it.
//!
//! Pattern: Adapter for the candidates of the capability `ChoosesFrom` (a person is written as an item by its id) and two small
//! value types (`Phase`, `Notice`) the list is drawn from.

use std::sync::Arc;

use fs_components_form::capability::Candidates;
use fs_components_form::component::ItemKey;
use fs_kernel_types::value_kind::Written;
use fs_kernel_types::{BasicValue, Page, PageCursor, PersonRef, Reference};

use super::model::PickerError;
use super::offer::PersonOfferPage;
use super::source::CandidateSource;

/// How a person's id is written as the IRI of an [`ItemKey`] (the id after it, as given).
const PERSON_IRI: &str = "urn:fs-person:";

/// The item of `person`; none for an id that is no valid IRI tail.
pub(super) fn item_of(person: &PersonRef) -> Option<ItemKey> {
    Reference::parse(&format!("{PERSON_IRI}{}", person.id.canonical()))
        .ok()
        .map(ItemKey::Record)
}

/// The text of the id an item was written from by [`item_of`].
pub(super) fn id_text_of(item: &ItemKey) -> Option<String> {
    match item {
        ItemKey::Record(record) => record
            .canonical()
            .strip_prefix(PERSON_IRI)
            .map(str::to_owned),
        ItemKey::Choice(_) => None,
    }
}

/// Pattern: Adapter – a [`CandidateSource`] as the `Candidates` of the capability `ChoosesFrom`. It answers from what the source
/// has now: "not there yet" and a failure are an empty page (the picker draws those states from its own `Phase`).
pub(super) struct PeopleCandidates {
    pub(super) source: Arc<dyn CandidateSource>,
    pub(super) limit: usize,
}

impl Candidates for PeopleCandidates {
    fn find(&self, typed: &Written, _from: Option<&PageCursor>) -> Page<ItemKey> {
        let found = self
            .source
            .offers(typed.as_str(), self.limit)
            .ok()
            .flatten()
            .map(|page| page.items)
            .unwrap_or_default();
        Page {
            items: found.iter().filter_map(|c| item_of(&c.person)).collect(),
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
    Offered(PersonOfferPage),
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

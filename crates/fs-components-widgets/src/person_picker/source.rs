//! The source of the candidates.
//!
//! Pattern: Strategy. The picker calls it; the program implements it over its people directory (`suggest` for `offers`,
//! `asker` for `own_person`, `resolve_many` for `name_of_person`). It answers from what it already has: a source that must wait
//! on a socket answers `Ok(None)` ("still loading") and the program calls `PersonPicker::refresh` when the answer is there, so
//! the interface thread never blocks. A person is the contract's `fs_kernel_types::PersonRef` (an IRI, a kind), never a bare string.

use fs_kernel_types::PersonRef;

use super::model::PickerError;
use super::offer::PersonOfferPage;

/// Where the people come from.
pub trait CandidateSource: Send + Sync {
    /// Offers for `query` (empty = the first ones in the source's order), at most `limit`, in the source's rank.
    /// `Ok(None)` = not there yet (the picker shows the loading surface); `Err` = could not (the picker shows the error).
    ///
    /// # Errors
    /// The source could not answer; the picker shows the code and the parameter.
    fn offers(&self, query: &str, limit: usize) -> Result<Option<PersonOfferPage>, PickerError>;

    /// The asking person's own reference ("assign to me"). `Ok(None)` = signed out or no own card set (not an error: the
    /// picker says "set your own card first").
    ///
    /// # Errors
    /// The source could not answer.
    fn own_person(&self) -> Result<Option<PersonRef>, PickerError> {
        Ok(None)
    }

    /// The name the source releases for `person` now, for a chosen row that is not among the offers. Asked at each draw,
    /// never stored by the picker. `None` = nothing released.
    fn name_of_person(&self, _person: &PersonRef) -> Option<String> {
        None
    }
}

//! What a source offers: a person by the contract's reference, and what the source releases of them.
//!
//! Pattern: Value object. The reference is `fs_kernel_types::PersonRef` (an IRI, a kind, an optional frozen copy), never a bare string;
//! the picker passes it on and never reads inside it.

use fs_kernel_types::PersonRef;

/// One person the source offers. `display` and `detail` are what the source releases for this ask; `None` means it releases
/// nothing, and the picker shows "name not shared", never a guess.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonOffer {
    /// Who.
    pub person: PersonRef,
    /// The name, if the source releases it.
    pub display: Option<String>,
    /// A second line (what matched: an address, an organisation), if the source releases it.
    pub detail: Option<String>,
}

impl PersonOffer {
    /// An offer by reference alone (nothing released).
    #[must_use]
    pub fn new(person: PersonRef) -> Self {
        Self {
            person,
            display: None,
            detail: None,
        }
    }

    /// With the released name.
    #[must_use]
    pub fn named(mut self, display: impl Into<String>) -> Self {
        self.display = Some(display.into());
        self
    }

    /// With the released second line.
    #[must_use]
    pub fn detailed(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The answer of a search: the offers in the source's rank, and whether there are more than were asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PersonOfferPage {
    /// In rank order (the source's, not ours).
    pub items: Vec<PersonOffer>,
    /// More exist than `limit`.
    pub more: bool,
}

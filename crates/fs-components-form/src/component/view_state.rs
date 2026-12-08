//! The view state handed from one component to another.
//!
//! Pattern: Memento – what is kept is typed values under keys; the keeper reads nothing else of the component.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::Canonical;

use super::word_name;

word_name!(
    /// What one entry of a [`ViewState`] is about.
    ViewKey
);

/// Pattern: Memento – an ordered list of typed values, never JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewState(pub Vec<(ViewKey, Canonical)>);

impl ViewState {
    /// Nothing kept.
    pub const EMPTY: Self = Self(Vec::new());
}

//! Changing values.
//!
//! Pattern: Mixin over a State object – what was typed, kept and refused lives in [`Draft`]. Whether it may be typed at all
//! is a state (`HasState`, aspect `Write`), not asked here.

use fs_types::TypeProblem;
use fs_types::value_kind::{PartName, Written};

use super::Told;
use crate::component::{ItemKey, Mounted};

/// Pattern: Value Object – which value of the component a draft is about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DraftAt {
    /// Of this record; `None` = the one shown or a new one.
    pub item: Option<ItemKey>,
    /// This part of a whole; `None` = the whole value.
    pub part: Option<PartName>,
}

/// Pattern: State – the drafts of a component; it keeps them over a rebuild, writes, and reads again after an accept.
pub trait Draft: Send + Sync {
    /// The reader typed.
    fn type_in(&self, at: &DraftAt, typed: &Written) -> Told;

    /// What is kept at `at`.
    fn kept(&self, at: &DraftAt) -> Option<Written>;

    /// Why what is kept is not a value of its kind.
    fn problem(&self, at: &DraftAt) -> Option<TypeProblem>;

    /// Write it.
    fn commit(&self, at: &DraftAt) -> Told;

    /// Drop it.
    fn discard(&self, at: &DraftAt) -> Told;
}

/// Pattern: Mixin over a State object – editing.
pub trait Edits: Mounted {
    /// The ONE accessor a component writes.
    fn draft(&self) -> &dyn Draft;

    /// The reader typed.
    fn type_in(&self, at: &DraftAt, typed: &Written) -> Told {
        self.draft().type_in(at, typed)
    }

    /// Write the draft.
    fn commit(&self, at: &DraftAt) -> Told {
        self.draft().commit(at)
    }

    /// Drop the draft.
    fn discard(&self, at: &DraftAt) -> Told {
        self.draft().discard(at)
    }
}

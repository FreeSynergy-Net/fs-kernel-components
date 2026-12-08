//! Choosing from a set of candidates.
//!
//! Pattern: Mixin over a State object, with a Strategy for the candidates (a fixed list or a search).

use fs_types::value_kind::Written;

use super::{Cursor, Picked, Told};
use crate::component::{ItemKey, Mounted};

/// Pattern: Value Object – how many may be chosen. A closed set of two, from the field's `multiple`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// At most one.
    One,
    /// Any number.
    Many,
}

/// Pattern: Value Object – one page of candidates.
#[derive(Clone, Debug)]
pub struct CandidatePage {
    /// The candidates in order.
    pub items: Vec<ItemKey>,
    /// Where the next page starts; `None` = this was the last.
    pub next: Option<Cursor>,
}

/// Pattern: Strategy – where candidates come from; replaces the three ports of today (`ChoiceSource`, `CandidateSource`,
/// `ReferenceSource`) at CV-15.
pub trait Candidates: Send + Sync {
    /// The candidates that fit what was typed, from `from` on.
    fn find(&self, typed: &Written, from: Option<&Cursor>) -> CandidatePage;
}

/// Pattern: State – what is chosen; after-removal and at-start rules live here.
pub trait Picks: Send + Sync {
    /// One or many.
    fn pick(&self) -> Pick;

    /// Choose `item`.
    fn choose(&self, item: &ItemKey) -> Told;

    /// Take `item` back.
    fn unchoose(&self, item: &ItemKey) -> Told;

    /// What is chosen.
    fn chosen(&self) -> Picked;

    /// Narrow the candidates by typing.
    fn narrow(&self, typed: &Written) -> Told;
}

/// Pattern: Mixin over a State object – choose from a set; one or many is a variant of the state, not another component.
pub trait ChoosesFrom: Mounted {
    /// The ONE accessor a component writes.
    fn picks(&self) -> &dyn Picks;

    /// Choose `item`.
    fn choose(&self, item: &ItemKey) -> Told {
        self.picks().choose(item)
    }

    /// Take `item` back.
    fn unchoose(&self, item: &ItemKey) -> Told {
        self.picks().unchoose(item)
    }

    /// What is chosen.
    fn chosen(&self) -> Picked {
        self.picks().chosen()
    }
}

//! Choosing from a set of candidates.
//!
//! Pattern: Mixin over a State object, with a Strategy for the candidates (a fixed list or a search).

use std::sync::{Arc, Mutex};

use fs_types::value_kind::Written;
use fs_types::{Page, PageCursor};

use super::{Listing, Picked, Told};
use crate::component::{ItemKey, Mounted, ViewState};

/// Pattern: Value Object – how many may be chosen. A closed set of two, from the field's `multiple`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// At most one.
    One,
    /// Any number.
    Many,
}

/// Pattern: Strategy – where candidates come from; replaces the three ports of today (`ChoiceSource`, `CandidateSource`,
/// `ReferenceSource`) at CV-15.
pub trait Candidates: Send + Sync {
    /// The candidates that fit what was typed, from `from` on.
    fn find(&self, typed: &Written, from: Option<&PageCursor>) -> Page<ItemKey>;
}

/// What [`Picks`] keeps.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
struct Chosen {
    picked: Picked,
    typed: Written,
}

/// Pattern: State – what is chosen and what was typed; after-removal and at-start rules live here, once.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Picks {
    pick: Pick,
    candidates: Arc<dyn Candidates>,
    chosen: Mutex<Chosen>,
}

impl Picks {
    /// Nothing chosen, nothing typed.
    pub fn new(pick: Pick, candidates: Arc<dyn Candidates>) -> Self {
        Self {
            pick,
            candidates,
            chosen: Mutex::new(Chosen {
                picked: Picked::default(),
                typed: Written::new(""),
            }),
        }
    }

    /// Take the choice of `listing`: `Some` replaces the chosen, none keeps it; the typed text is kept.
    pub fn renew(&self, listing: &Listing) -> Told {
        todo!("CV-3d body: {:?}", listing.chosen())
    }

    /// One or many.
    pub fn pick(&self) -> Pick {
        todo!("CV-3d body")
    }

    /// The candidates narrowed by what was typed, from `from` on.
    pub fn candidates(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        todo!("CV-3d body: {from:?}")
    }

    /// Choose `item`.
    pub fn choose(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// Take `item` back.
    pub fn unchoose(&self, item: &ItemKey) -> Told {
        todo!("CV-3d body: {item:?}")
    }

    /// What is chosen.
    pub fn chosen(&self) -> Picked {
        todo!("CV-3d body")
    }

    /// Narrow the candidates by typing.
    pub fn narrow(&self, typed: &Written) -> Told {
        todo!("CV-3d body: {typed:?}")
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3d body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3d body: {view:?}")
    }
}

/// Pattern: Mixin over a State object – choose from a set; one or many is a variant of the state, not another component.
pub trait ChoosesFrom: Mounted {
    /// The ONE accessor a component writes.
    fn picks(&self) -> &Picks;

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

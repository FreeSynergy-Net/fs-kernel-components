//! Changing values.
//!
//! Pattern: Mixin over a State object – what was typed, kept and refused lives in [`Draft`]. Whether it may be typed at all
//! is a state (`HasState`, aspect `Write`), not asked here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_types::TypeProblem;
use fs_types::value_kind::{PartName, ValueKind, Written};

use super::{Done, Told};
use crate::component::{ItemKey, Mounted, ViewState};
use crate::form_write::FormWrite;

/// Pattern: Value Object – which value of the component a draft is about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DraftAt {
    /// Of this record; `None` = the one shown or a new one.
    pub item: Option<ItemKey>,
    /// This part of a whole; `None` = the whole value.
    pub part: Option<PartName>,
}

/// Pattern: State – the drafts of a component; it keeps them over a rebuild, writes, and reads again after an accept. A
/// problem is what `ValueKind::check` says: no check is copied.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Draft {
    kind: Arc<dyn ValueKind>,
    sink: Arc<dyn FormWrite>,
    kept: Mutex<HashMap<DraftAt, Written>>,
}

impl Draft {
    /// No draft yet, for values of `kind`.
    pub fn new(kind: Arc<dyn ValueKind>, sink: Arc<dyn FormWrite>) -> Self {
        Self {
            kind,
            sink,
            kept: Mutex::new(HashMap::new()),
        }
    }

    /// The reader typed.
    pub fn type_in(&self, at: &DraftAt, typed: &Written) -> Told {
        let mut kept = self
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if kept
            .get(at)
            .is_some_and(|old| old.as_str() == typed.as_str())
        {
            return Told::Yes(Done::Unchanged);
        }
        kept.insert(at.clone(), typed.clone());
        Told::Yes(Done::Changed)
    }

    /// What is kept at `at`.
    pub fn kept(&self, at: &DraftAt) -> Option<Written> {
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(at)
            .cloned()
    }

    /// Why what is kept is not a value of its kind.
    pub fn problem(&self, at: &DraftAt) -> Option<TypeProblem> {
        self.kept(at)
            .and_then(|typed| self.kind.check(&typed).err())
    }

    /// Write it.
    pub fn commit(&self, at: &DraftAt) -> Told {
        todo!("CV-3d body: {at:?}")
    }

    /// Drop it.
    pub fn discard(&self, at: &DraftAt) -> Told {
        let gone = self
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(at)
            .is_some();
        Told::Yes(if gone { Done::Changed } else { Done::Unchanged })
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

/// Pattern: Mixin over a State object – editing.
pub trait Edits: Mounted {
    /// The ONE accessor a component writes.
    fn draft(&self) -> &Draft;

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

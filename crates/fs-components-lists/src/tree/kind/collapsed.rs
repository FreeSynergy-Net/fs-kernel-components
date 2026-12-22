//! Which parents of a tree are closed.
//!
//! Pattern: Memento – the closed parents are the view state only a tree has: parked as typed entries (`collapsed-record`,
//! `collapsed-choice`, the same tail the selection uses) and taken back by the next tree, so they survive a switch of the
//! component.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use fs_components_form::capability::{Done, Edges, Told};
use fs_components_form::component::{ItemKey, ViewKey, ViewState};
use fs_kernel_types::BasicType;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::{BasicKind, ValueKind, Written};

use super::model::child_kind;
use crate::list::item_key;

/// The head of the key of an entry; `record` or `choice` follows.
const KEY_HEAD: &str = "collapsed-";

/// Pattern: Memento (keeper) – the parents the person closed. Told, not read: the tree tells it to close or open a parent and asks
/// it whether a row is hidden.
#[derive(Debug, Default)]
pub struct Collapsed {
    set: Mutex<HashSet<ItemKey>>,
}

impl Collapsed {
    /// Close the parent `key`.
    pub fn collapse(&self, key: &ItemKey) -> Told {
        let mut set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        Told::Yes(changed(set.insert(key.clone())))
    }

    /// Open the parent `key`.
    pub fn expand(&self, key: &ItemKey) -> Told {
        let mut set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        Told::Yes(changed(set.remove(key)))
    }

    /// Whether the parent `key` is closed.
    #[must_use]
    pub fn is_closed(&self, key: &ItemKey) -> bool {
        let set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        set.contains(key)
    }

    /// Whether the row of `key` is hidden: a parent above it, at any depth, is closed. A loop in the edges is cut.
    #[must_use]
    pub fn hides(&self, edges: &Edges, key: &ItemKey) -> bool {
        let Some(kind) = child_kind() else {
            return false;
        };
        let all = edges.all();
        let mut seen = HashSet::new();
        let mut at = key.clone();
        while seen.insert(at.clone()) {
            let Some(above) = all.iter().find(|e| e.to == at && e.kind == kind) else {
                return false;
            };
            if self.is_closed(&above.from) {
                return true;
            }
            at = above.from.clone();
        }
        false
    }

    /// The closed parents as view state, ordered so that equal sets are equal state.
    #[must_use]
    pub fn keep(&self) -> ViewState {
        let set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        let mut closed: Vec<&ItemKey> = set.iter().collect();
        closed.sort_by_key(|k| k.as_text());
        let kind = BasicKind::of(BasicType::Text);
        let entries = closed.into_iter().filter_map(|key| {
            let tail = match key {
                ItemKey::Record(_) => "record",
                ItemKey::Choice(_) => "choice",
            };
            let view_key = ViewKey::parse(&format!("{KEY_HEAD}{tail}")).ok()?;
            let value = kind.as_ref()?.check(&Written::new(&key.as_text())).ok()?;
            Some((view_key, value))
        });
        ViewState(entries.collect())
    }

    /// Take over the closed parents another tree parked; a view with none of them leaves this one alone.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let taken: HashSet<ItemKey> = view
            .0
            .iter()
            .filter(|(key, _)| key.as_str().starts_with(KEY_HEAD))
            .filter_map(|(_, value)| item_key(value.as_str()))
            .collect();
        if taken.is_empty() {
            return Told::Yes(Done::Unchanged);
        }
        let mut set = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        let was = std::mem::replace(&mut *set, taken);
        Told::Yes(changed(was != *set))
    }
}

fn changed(did: bool) -> Done {
    if did { Done::Changed } else { Done::Unchanged }
}

//! The looks of one kind, by name, with a default look.
//!
//! Pattern: Registry (name -> look) + Null Object (the default look answers for every word nobody knows).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{Look, LookName};

type Shared<V, S> = Arc<dyn Look<Value = V, Shown = S>>;

/// A word that named no look: the host shows it (status line, log); it is never silent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLook {
    /// The word as it was asked.
    pub asked: String,
    /// The look that was used instead.
    pub used: LookName,
}

/// The look a word resolves to, and the notice when the word was not known.
pub struct Resolved<V, S> {
    /// The look to use.
    pub look: Shared<V, S>,
    /// `Some` when the word named no look and the default look stands in.
    pub unknown: Option<UnknownLook>,
}

/// The looks of one kind: name to look, and the one default.
pub struct LookRegistry<V, S> {
    looks: BTreeMap<LookName, Shared<V, S>>,
    default: LookName,
}

impl<V, S> LookRegistry<V, S> {
    /// A registry whose default look is `default`.
    pub fn new(default: Shared<V, S>) -> Self {
        let name = default.name().clone();
        let mut looks = BTreeMap::new();
        looks.insert(name.clone(), default);
        Self {
            looks,
            default: name,
        }
    }

    /// Adds a look; one with the same name replaces the earlier one.
    #[must_use]
    pub fn with(mut self, look: Shared<V, S>) -> Self {
        self.looks.insert(look.name().clone(), look);
        self
    }

    /// The look a settings word names; a word that is no name, or names no look, gives the default look and the notice.
    pub fn resolve(&self, word: &str) -> Resolved<V, S> {
        let found = LookName::parse(word)
            .ok()
            .and_then(|name| self.looks.get(&name));
        match found {
            Some(look) => Resolved {
                look: Arc::clone(look),
                unknown: None,
            },
            None => Resolved {
                look: Arc::clone(&self.looks[&self.default]),
                unknown: Some(UnknownLook {
                    asked: word.to_owned(),
                    used: self.default.clone(),
                }),
            },
        }
    }

    /// The names of the looks, in order: what the setting offers.
    pub fn names(&self) -> Vec<&LookName> {
        self.looks.keys().collect()
    }

    /// The name of the default look.
    pub fn default_name(&self) -> &LookName {
        &self.default
    }
}

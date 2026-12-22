//! The looks of one kind, by name, with a default look.
//!
//! Pattern: Registry (`fs_kernel_registry::Registry`, the one registry of variants) + Null Object (the default look answers for every
//! word nobody knows). This type adds only the default look and `resolve`.

use fs_kernel_registry::{Refused, Registry};
use fs_kernel_types::{CheckedName, TypeProblem};

use crate::{Look, LookName};

type Boxed<V, S> = Box<dyn Look<Value = V, Shown = S>>;

/// Why a look was not taken in.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LookRefused {
    /// Its key is no look name.
    Name(TypeProblem),
    /// The registry refused it (a look of that name is there already).
    Registry(Refused),
}

/// A word that named no look: the host shows it (status line, log); it is never silent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLook {
    /// The word as it was asked.
    pub asked: String,
    /// The look that was used instead.
    pub used: LookName,
}

/// The look a word resolves to, and the notice when the word was not known.
pub struct Resolved<'a, V, S> {
    /// The look to use.
    pub look: &'a dyn Look<Value = V, Shown = S>,
    /// `Some` when the word named no look and the default look stands in.
    pub unknown: Option<UnknownLook>,
}

/// The looks of one kind: the registry of variants and the one default.
pub struct LookRegistry<V, S> {
    looks: Registry<dyn Look<Value = V, Shown = S>>,
    default: LookName,
}

impl<V, S> LookRegistry<V, S> {
    /// A registry whose default look is `default`.
    ///
    /// # Errors
    /// [`LookRefused::Name`] when its key is no look name.
    pub fn new(default: Boxed<V, S>) -> Result<Self, LookRefused> {
        let name = LookName::parse(default.key()).map_err(LookRefused::Name)?;
        let mut looks = Registry::new();
        looks.insert(default).map_err(LookRefused::Registry)?;
        Ok(Self {
            looks,
            default: name,
        })
    }

    /// Adds a look.
    ///
    /// # Errors
    /// [`LookRefused::Name`] for a key that is no look name; [`LookRefused::Registry`] when a look of that name is there already (a
    /// second look under a taken name is refused, never replaces the first).
    pub fn with(mut self, look: Boxed<V, S>) -> Result<Self, LookRefused> {
        LookName::parse(look.key()).map_err(LookRefused::Name)?;
        self.looks.insert(look).map_err(LookRefused::Registry)?;
        Ok(self)
    }

    /// The look a settings word names; a word that is no name, or names no look, gives the default look and the notice.
    ///
    /// # Panics
    /// Never: the default look is registered by `new` and the registry has no removal.
    pub fn resolve(&self, word: &str) -> Resolved<'_, V, S> {
        let found = LookName::parse(word)
            .ok()
            .and_then(|name| self.looks.get(name.as_str()));
        match found {
            Some(look) => Resolved {
                look,
                unknown: None,
            },
            None => Resolved {
                look: self
                    .looks
                    .get(self.default.as_str())
                    .expect("the default look is registered in `new`"),
                unknown: Some(UnknownLook {
                    asked: word.to_owned(),
                    used: self.default.clone(),
                }),
            },
        }
    }

    /// The names of the looks, in order: what the setting offers.
    pub fn names(&self) -> Vec<&str> {
        self.looks.keys().collect()
    }

    /// The name of the default look.
    pub fn default_name(&self) -> &LookName {
        &self.default
    }
}

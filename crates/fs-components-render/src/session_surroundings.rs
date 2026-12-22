//! The surroundings of ONE window session: the languages its reader wants (and the shared sets), replaced whole when a setting changes.
//!
//! Pattern: Context Object holder — the host session owns one [`SessionSurroundings`] (cheap to clone, every clone is the same cell);
//! [`fs_kernel_types::variants::Surroundings`] itself is never changed, a new one takes its place (`replace`) and whoever builds reads
//! [`SessionSurroundings::current`] AT EACH BUILD, so no place keeps a copy of a language. It is an instance, never a process global.

use std::sync::{Arc, PoisonError, RwLock};

use fs_kernel_types::variants::{CommonSets, LanguageChain, Surroundings};

/// The one cell of a session that holds the current [`Surroundings`].
#[derive(Clone, Debug)]
pub struct SessionSurroundings(Arc<RwLock<Arc<Surroundings>>>);

impl SessionSurroundings {
    /// A session that starts with `languages` (the environment of the process is the host's start value) and no shared set yet.
    #[must_use]
    pub fn new(languages: LanguageChain) -> Self {
        Self::of(Surroundings::new(languages, CommonSets::default()))
    }

    /// A session that starts with `surroundings`.
    #[must_use]
    pub fn of(surroundings: Surroundings) -> Self {
        Self(Arc::new(RwLock::new(Arc::new(surroundings))))
    }

    /// The surroundings now; read it again at the next build, never keep it.
    #[must_use]
    pub fn current(&self) -> Arc<Surroundings> {
        Arc::clone(&self.0.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// The languages now.
    #[must_use]
    pub fn languages(&self) -> LanguageChain {
        self.current().languages().clone()
    }

    /// `languages` take the place of the old ones; the shared sets stay.
    pub fn replace_languages(&self, languages: LanguageChain) {
        let mut held = self.0.write().unwrap_or_else(PoisonError::into_inner);
        *held = Arc::new(Surroundings::new(languages, held.common().clone()));
    }
}

//! A copy of a picker.
//!
//! Pattern: Prototype - the copy is built like a new picker over the same source and takes over the state of the capability.

use std::sync::Arc;

use fs_components_form::capability::Picks;

use super::phase::PeopleCandidates;
use super::state::Picking;

/// A copy keeps what is chosen and typed (the state of the capability is carried over, not shared), as the derived `Clone` did.
impl Clone for Picking {
    fn clone(&self) -> Self {
        let picks = Picks::new(
            self.picks.pick(),
            Arc::new(PeopleCandidates {
                source: Arc::clone(&self.source),
                limit: self.limit,
            }),
        );
        let _told = picks.take_over(&self.picks.keep());
        Self {
            source: Arc::clone(&self.source),
            picks,
            people: self.people.clone(),
            typed: self.typed.clone(),
            phase: self.phase.clone(),
            cursor: self.cursor.clone(),
            known: self.known.clone(),
            selection: self.selection,
            require_choice: self.require_choice,
            limit: self.limit,
            notice: self.notice.clone(),
        }
    }
}

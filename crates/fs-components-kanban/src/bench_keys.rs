//! The keyboard of the board: where its keys are looked up, and the press.
//!
//! Pattern: Adapter (split from `bench.rs`): a press is turned into an action word by the key map of the route and told to the state.

use crate::bench::BoardBench;
use crate::state::Action;
use fs_components_form::keymap::KeyRoute;
use fs_components_widgets::keys::KeyEvent;

impl BoardBench {
    /// Look the keys up in this route (the key map of the window, a person's chords laid over it).
    #[must_use]
    pub fn keys(mut self, keys: KeyRoute) -> Self {
        self.keys = keys;
        self
    }

    /// A key press. True if the board used it (the caller may stop it travelling on).
    pub fn press_key(&self, event: &KeyEvent) -> bool {
        self.sync_rights();
        let action = self.with_source(|s| s.key(&self.keys, event, self.source.as_ref()));
        let used = action != Action::None;
        self.perform(action);
        used
    }
}

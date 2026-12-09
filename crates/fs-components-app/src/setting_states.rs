//! The states of a setting's element, told from the ruling of its entry (CUT-settings-new-shape §3.1).
//!
//! Pattern: Adapter – a ruling of `fs-settings` told to `HasState` of the component base. It stands here because
//! `fs-settings` is published to the registry and the component base is not; the element itself holds no `if`.

use fs_components_form::capability::Told;
use fs_components_form::state::HasState;
use fs_settings::{EntryRuling, SettingEntry};

/// Pattern: Adapter – tells an element what a ruling on its setting means.
pub trait TellStates {
    /// Tells every aspect of `to`; the answers joined.
    fn tell_states(&self, to: &dyn HasState) -> Told;
}

impl TellStates for EntryRuling {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        todo!()
    }
}

impl TellStates for SettingEntry {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        todo!()
    }
}

//! The states of a setting's element, told from the ruling of its entry (CUT-settings-new-shape §3.1).
//!
//! Pattern: Adapter – a ruling of `fs-settings` told to `HasState` of the component base. It stands here because
//! `fs-settings` is published to the registry and the component base is not; the element itself holds no `if`.

use fs_components_commands::TextKey;
use fs_components_form::capability::{Done, Told};
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_kernel_decision::{Reasons, Ruling, Why};
use fs_settings::{EntryRuling, SettingEntry, SettingWhy};
use fs_types::contract_name::CheckedName;

/// §3.1 as data: the reasons that stand on another aspect than `Write` (`readonly`). A reason not listed, also one
/// added later, closes the writing. The instance lock is a 403 on `Use`, so it draws `locked`.
const ELSEWHERE: [(&str, Aspect); 2] = [
    ("settings.locked", Aspect::Use),
    ("settings.does-not-fit", Aspect::Value),
];

fn aspect_of(why: &SettingWhy) -> Aspect {
    let code = why.code();
    ELSEWHERE
        .iter()
        .find(|(listed, _)| *listed == code.as_str())
        .map_or(Aspect::Write, |(_, aspect)| *aspect)
}

/// What `ruling` says about one aspect. `Nothing` stays nothing for every aspect: the element is hidden.
fn about(ruling: &Ruling<(), Reasons<SettingWhy>>, aspect: Aspect) -> Ruling<Allowed, Reason> {
    match ruling {
        Ruling::No(reasons) => reasons.iter().find(|why| aspect_of(why) == aspect).map_or(
            Ruling::Yes(Allowed),
            |why| {
                let text = TextKey::new(why.code().as_str());
                Ruling::No(Reason::new(why, text))
            },
        ),
        Ruling::Nothing => Ruling::Nothing,
        Ruling::NotYet(pending) if aspect == Aspect::Write => Ruling::NotYet(pending.clone()),
        Ruling::Yes(()) | Ruling::NotYet(_) => Ruling::Yes(Allowed),
    }
}

/// Pattern: Adapter – tells an element what a ruling on its setting means.
pub trait TellStates {
    /// Tells every aspect of `to`; the answers joined.
    fn tell_states(&self, to: &dyn HasState) -> Told;
}

impl TellStates for EntryRuling {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        let tell = |aspect| to.tell(aspect, about(self.ruling(), aspect));
        [Aspect::Use, Aspect::Write, Aspect::Value]
            .into_iter()
            .fold(tell(Aspect::Show), |told, aspect| {
                told.and(tell(aspect), |a, b| if a == Done::Changed { a } else { b })
            })
    }
}

impl TellStates for SettingEntry {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        self.writable().tell_states(to)
    }
}

#[cfg(test)]
mod tests;

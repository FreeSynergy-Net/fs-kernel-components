//! Blinc 3.4 disposes the scope of a merged build at once or at the next merge: what the control keeps must not belong to it.
//!
//! Pattern: none (tests) — draw inside a scope of its own, dispose it as the window does, then read what the control keeps.

use std::sync::{Arc, Mutex};

use blinc_core::owner::Owner;
use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};

use super::{Act, Inner, Plain};
use crate::select::{Entry, Labels, Props, State};

#[test]
fn the_list_of_several_choices_keeps_its_signal_when_the_build_is_discarded() {
    if !BlincContextState::is_initialized() {
        BlincContextState::init(
            global_graph(),
            Arc::new(Mutex::new(HookState::new())),
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
    }
    blinc_theme::ThemeState::init(blinc_cn::cn_bundle(), blinc_theme::ColorScheme::Light);
    let mut state = State::new(
        vec![Entry::new("urn:1", "One"), Entry::new("urn:2", "Two")],
        Props::default().multiple(true),
    );
    state.toggle("urn:2");
    let nothing: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let act = Act {
        pick: Arc::clone(&nothing),
        tick: Arc::clone(&nothing),
        typed: nothing,
        create: None,
    };
    let plain = Plain::new();
    let build = Owner::default();
    build.run(|| plain.draw(260.0, "s", &state, &Labels::default(), &act));
    build.dispose();
    let key = format!("{}_values", plain.slot.key());
    let values = BlincContextState::get().use_signal_keyed(&key, Vec::<String>::new);
    assert_eq!(values.try_get(), Some(vec!["urn:2".to_owned()]));
    values.set(vec!["urn:1".to_owned()]);
    assert_eq!(values.try_get(), Some(vec!["urn:1".to_owned()]));
}

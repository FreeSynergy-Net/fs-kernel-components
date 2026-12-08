//! The state object every mounted component holds.
//!
//! Pattern: State – the one object that keeps what holds and why; the component only draws it.

use std::sync::Mutex;

use fs_kernel_decision::{Pending, Ruling};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Allowed, Aspect, Decided, Reason};
use crate::capability::Told;
use crate::component::{ShownValue, ViewState, word_name};

word_name!(
    /// A word of the contract's state vocabulary (data).
    StateName
);

/// Pattern: Value Object – a state nobody decides: the toolkit's input or the shown value reports it. A closed set of the
/// WAI-ARIA and contract words that need no reason, so `disabled` or `readonly` cannot come in this way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interaction {
    /// `hover`.
    Hover,
    /// `focus`.
    Focus,
    /// `cursor`.
    Cursor,
    /// `pressed`.
    Pressed,
    /// `editing`.
    Editing,
    /// `selected`.
    Selected,
    /// `current`.
    Current,
    /// `checked`.
    Checked,
    /// `expanded` (off = `collapsed`).
    Expanded,
    /// `open`.
    Open,
    /// `required` (from the type).
    Required,
    /// `invisible` (layout: keeps its room).
    Invisible,
}

/// Pattern: Value Object – on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// It holds.
    On,
    /// It does not.
    Off,
}

/// Pattern: Value Object – whether a state holds and why.
#[derive(Clone, Debug)]
pub enum Holding {
    /// It does not hold.
    No,
    /// It holds and needs no reason.
    Plain,
    /// It holds because of this.
    Decided(Decided),
}

/// What [`States`] keeps: the own states and what the parent passed down, side by side (both reasons stay).
#[expect(dead_code, reason = "read by the bodies (CV-3e)")]
struct Layers {
    own: Vec<(Aspect, Decided)>,
    inherited: Vec<Decided>,
    sensed: Vec<Interaction>,
    /// The reason the last shown value was withheld (A6.3): content of this value, never inherited.
    withheld: Option<Reason>,
}

/// Pattern: State – keeps the states of one element, written once for every component; the component only draws them.
#[expect(dead_code, reason = "read by the bodies (CV-3e)")]
pub struct States {
    layers: Mutex<Layers>,
}

impl States {
    /// No state holds yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            layers: Mutex::new(Layers {
                own: Vec::new(),
                inherited: Vec::new(),
                sensed: Vec::new(),
                withheld: None,
            }),
        }
    }

    /// A decider's answer about one aspect.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the body consumes the ruling"
    )]
    pub fn tell(&self, aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Told {
        todo!("CV-3e body: {aspect:?} {ruling:?}")
    }

    /// The value now shown: keeps `Some(reason)` iff its top-level content is `Content::Withheld(reason)`, else none
    /// (A6.3). A withheld PART is mounted as its own child and tells its own states.
    pub fn shown(&self, value: &ShownValue) -> Told {
        todo!("CV-3e body: {}", value.kind)
    }

    /// The input or the value reports a state that needs no reason.
    pub fn sense(&self, state: Interaction, presence: Presence) -> Told {
        todo!("CV-3e body: {state:?} {presence:?}")
    }

    /// Whether `state` holds: the own one if it does, else the inherited one.
    pub fn holds(&self, state: &StateName) -> Holding {
        todo!("CV-3e body: {state}")
    }

    /// Every decided state, the own ones first, then the inherited ones.
    pub fn decided(&self) -> Vec<Decided> {
        todo!("CV-3e body")
    }

    /// What a wait is about, if busy.
    pub fn waiting(&self) -> Option<Pending> {
        todo!("CV-3e body")
    }

    /// Replace the inherited layer by what `parent` passes down: hidden, disabled, unsupported, locked, readonly and busy;
    /// never invalid, never an [`Interaction`] word. The host calls it after every `tell` on a container.
    pub fn inherit(&self, parent: &States) -> Told {
        todo!("CV-3e body: {}", parent.decided().len())
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3e body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3e body: {view:?}")
    }
}

impl Default for States {
    fn default() -> Self {
        Self::new()
    }
}

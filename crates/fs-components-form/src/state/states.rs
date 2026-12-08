//! The state object every mounted component holds.
//!
//! Pattern: State – the one object that keeps what holds and why; the component only draws it.

use fs_kernel_decision::{Pending, Ruling};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Allowed, Aspect, Decided, Reason};
use crate::capability::Told;
use crate::component::word_name;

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

/// Pattern: State – keeps the states of one element.
pub trait States: Send + Sync {
    /// A decider's answer about one aspect.
    fn tell(&self, aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Told;

    /// The input or the value reports a state that needs no reason.
    fn sense(&self, state: Interaction, presence: Presence) -> Told;

    /// Whether `state` holds.
    fn holds(&self, state: &StateName) -> Holding;

    /// Every decided state, the own ones first, then the inherited ones.
    fn decided(&self) -> Vec<Decided>;

    /// What a wait is about, if busy.
    fn waiting(&self) -> Option<Pending>;

    /// Take over what `parent` holds down to its children (Addendum 4): hidden, disabled and busy with the parent's reason;
    /// the own reason stays beside it.
    fn inherit(&self, parent: &dyn States) -> Told;
}

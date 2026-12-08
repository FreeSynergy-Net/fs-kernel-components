//! What a ruling makes of an aspect.
//!
//! Pattern: Value Object – there is no variant of a locked look without its reason, so one cannot be built.
//! The table of Addendum 5 §A5.4 stands ONLY in [`Decided::of`].

use fs_kernel_decision::{Pending, Ruling};

use super::{Allowed, Reason};

/// Pattern: Value Object – what a decider answers about. A closed set of four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Aspect {
    /// Is it there at all.
    Show,
    /// Can it be used.
    Use,
    /// Can its value be changed.
    Write,
    /// Is its value right.
    Value,
}

/// Pattern: Value Object – a state somebody decided. A closed set, the words of the contract.
#[derive(Clone, Debug)]
pub enum Decided {
    /// `hidden`.
    Hidden,
    /// `disabled`.
    Disabled(Reason),
    /// `unsupported`.
    Unsupported(Reason),
    /// `locked` (right × mode).
    Locked(Reason),
    /// `readonly`.
    ReadOnly(Reason),
    /// `invalid`.
    Invalid(Reason),
    /// `busy`, with what it waits for.
    Busy(Pending),
    /// The value exists, not for this reader (A6.3). Made ONLY by `States::shown`; [`Decided::of`] never yields it.
    Withheld(Reason),
}

impl Decided {
    /// The state `ruling` makes of `aspect`; `None` = nothing to mark.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the body consumes the ruling"
    )]
    pub fn of(aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Option<Self> {
        todo!("CV-3e body, after the trait review: {aspect:?} {ruling:?}")
    }
}

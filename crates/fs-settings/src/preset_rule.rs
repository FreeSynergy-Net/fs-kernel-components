//! The rule about writing a stored preset (new shape, signatures only: SN-1). It is about a preset, not a key, so it is
//! no part of the chain of [`crate::Surface::writable`].
//!
//! Pattern: Adapter (decision standard).

use std::fmt;

use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::{DecideAsync, Deciding, ProblemKind, ReasonCode, Why};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use crate::profiles::ProfileStore;
use crate::setting_why::{FORBIDDEN, SHIPPED};

/// Pattern: Value Object – the key of a profile subject.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SubjectKey(String);

impl CheckedName for SubjectKey {
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    fn parse(_text: &str) -> Result<Self, TypeProblem> {
        todo!("SN-3")
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubjectKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Parameter Object – a write of a stored preset: which subject, which name.
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct PresetAsk<'a> {
    subject: &'a SubjectKey,
    preset: &'a ProfileRef,
}

impl<'a> PresetAsk<'a> {
    /// The question for the preset `preset` of `subject`.
    #[must_use]
    pub fn new(subject: &'a SubjectKey, preset: &'a ProfileRef) -> Self {
        Self { subject, preset }
    }
}

/// Pattern: Value Object – the reason: this name is shipped; it is read only, a copy can be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipped {
    preset: ProfileRef,
}

impl Shipped {
    /// The shipped name.
    #[must_use]
    pub fn preset(&self) -> &ProfileRef {
        &self.preset
    }
}

impl Why for Shipped {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        SHIPPED
    }
}

/// Pattern: Adapter – the shipped-preset rule of [`ProfileStore`] as a decision. No = [`Shipped`].
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct ShippedReadOnly<'a> {
    store: &'a ProfileStore,
}

impl<'q> DecideAsync<PresetAsk<'q>> for ShippedReadOnly<'_> {
    type Yes = ();
    type No = Shipped;

    fn decide_async<'a>(&'a self, _given: &'a PresetAsk<'q>) -> Deciding<'a, (), Shipped> {
        todo!("SN-3")
    }
}

//! The rules about a write of a key as decision objects, with their reasons (new shape, signatures only: SN-1; bodies in
//! SN-3). The one place they are chained is [`crate::Surface::writable`].
//!
//! Pattern: Specification (decision standard) – one rule is one [`Decide`] object.

use fs_kernel_decision::{Decide, ProblemKind, ReasonCode, Ruling, Why};
use fs_types::TypeProblem;
use fs_types::value_kind::ValueKind;

use crate::declare::Declaration;
use crate::lock::Lock;
use crate::names::SettingKey;
use crate::program_rules::ProgramRules;
use crate::setting_why::{DOES_NOT_FIT, FORBIDDEN, GLOBAL_ONLY, INVALID, LOCKED};
use crate::store::Instance;
use crate::writable::Settled;
use crate::write_ask::WriteAsk;

/// Pattern: Specification – the instance lock wins, in every scope. No = [`Locked`].
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct LockHolds<'a> {
    instance: &'a Instance,
}

impl Decide<WriteAsk<'_>> for LockHolds<'_> {
    type Yes = ();
    type No = Locked;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<(), Locked> {
        todo!("SN-3")
    }
}

/// Pattern: Value Object – the reason: the key is locked; carries the lock as it is kept (reason, by, at).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    lock: Lock,
}

impl Locked {
    /// The lock as it is kept.
    #[must_use]
    pub fn lock(&self) -> &Lock {
        &self.lock
    }
}

impl Why for Locked {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        LOCKED
    }
}

/// Pattern: Specification – may programs change this key? Global scope: yes (the rule restricts only program writes).
/// Program scope: the stricter of the declaration's floor and the person's rule. No = [`GlobalOnly`].
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct ProgramMayOverride<'a> {
    rules: &'a ProgramRules,
    declared: &'a Declaration,
}

impl Decide<WriteAsk<'_>> for ProgramMayOverride<'_> {
    type Yes = ();
    type No = GlobalOnly;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<(), GlobalOnly> {
        todo!("SN-3")
    }
}

/// Pattern: Value Object – the reason: changed globally only; the key is what the "open in settings" action opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalOnly {
    key: SettingKey,
}

impl GlobalOnly {
    /// The key to open in the settings.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        &self.key
    }
}

impl Why for GlobalOnly {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        GLOBAL_ONLY
    }
}

/// Pattern: Specification – the new value fits the declared value kind. Yes = the checked value. No = [`DoesNotFit`].
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct FitsKind<'a> {
    /// Resolved once by the `Surface` from the declaration via `ValueKinds`.
    kind: &'a dyn ValueKind,
}

impl Decide<WriteAsk<'_>> for FitsKind<'_> {
    type Yes = Fit;
    type No = DoesNotFit;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<Fit, DoesNotFit> {
        todo!("SN-3")
    }
}

/// Pattern: Value Object – what the kind made of the change: set to the canonical value, reset, or nothing to check
/// (state ask). No public constructor.
#[expect(dead_code, reason = "SN-1 signatures: made and read from SN-3 on")]
pub struct Fit(Option<Settled>);

/// Pattern: Value Object – the reason, with the value kind's own problem (its text comes from the kind).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoesNotFit {
    problem: TypeProblem,
}

impl DoesNotFit {
    /// What the value kind found.
    #[must_use]
    pub fn problem(&self) -> TypeProblem {
        self.problem
    }
}

impl Why for DoesNotFit {
    fn kind(&self) -> &'static dyn ProblemKind {
        &INVALID
    }

    fn code(&self) -> ReasonCode {
        DOES_NOT_FIT
    }
}

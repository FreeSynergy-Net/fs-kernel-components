//! The rules about a write as decision objects, their reasons, and the one place they are chained
//! (new shape, signatures only: SN-1; bodies in SN-3).
//!
//! Pattern: Specification (decision standard) – one rule is one [`Decide`] object; [`Surface::writable`] combines them.

use fs_kernel_decision::{Decide, ProblemKind, ReasonCode, Reasons, Ruling, Why};

use crate::access::Surface;
use crate::declare::Declaration;
use crate::names::ProgramName;
use crate::profiles::ProfileStore;
use crate::program_rules::ProgramRules;
use crate::write_ask::WriteAsk;

/// Pattern: Value Object – why the locker locked, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockReason(String);

/// Pattern: Value Object – the reason of [`LockHolds`]: the instance locked the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    /// The locker's words.
    pub reason: LockReason,
}

/// Pattern: Specification (decision standard) – the instance lock wins. No = [`Locked`].
#[derive(Clone, Copy, Debug)]
pub struct LockHolds;

impl Decide<WriteAsk<'_>> for LockHolds {
    type Yes = ();
    type No = Locked;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<(), Locked> {
        todo!("SN-3")
    }
}

/// Pattern: Value Object – the program where a global-only key is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsProgram(ProgramName);

/// Pattern: Value Object – the reason of [`ProgramMayOverride`]: the key is changed globally only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalOnly {
    /// Where it can be changed.
    pub set_in: SettingsProgram,
}

/// Pattern: Specification – may programs change this key? Reads the person's program rule (data) and the declaration's
/// floor `by-nature = global` (a module's storage/sync keys); the floor can only make it stricter. No = [`GlobalOnly`].
/// Global scope: always `Nothing` (not its case).
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct ProgramMayOverride<'a> {
    rules: &'a ProgramRules,
}

impl Decide<WriteAsk<'_>> for ProgramMayOverride<'_> {
    type Yes = ();
    type No = GlobalOnly;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<(), GlobalOnly> {
        todo!("SN-3")
    }
}

/// Pattern: Value Object – the reason of [`FitsKind`]: the value does not fit the declared value kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoesNotFit;

/// Pattern: Specification – the value fits the declared value kind (`ValueKind::check`). No = [`DoesNotFit`].
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct FitsKind<'a> {
    declared: &'a Declaration,
}

impl Decide<WriteAsk<'_>> for FitsKind<'_> {
    type Yes = ();
    type No = DoesNotFit;

    fn decide(&self, _given: &WriteAsk<'_>) -> Ruling<(), DoesNotFit> {
        todo!("SN-3")
    }
}

/// Pattern: Adapter – the existing shipped-preset rule of [`ProfileStore`] seen as a decision.
///
/// OPEN (trait review SN-1R): no `Decide` impl yet. The cut names the reason like the rule itself, a [`WriteAsk`] names
/// no preset, and the store reads its shipped profiles asynchronously.
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct ShippedReadOnly<'a> {
    store: &'a ProfileStore,
}

/// Pattern: Adapter – the reason of any write rule behind one type, so rules with different reasons can be chained
/// and a new rule needs no change here.
#[derive(Debug)]
#[expect(dead_code, reason = "SN-1 signatures: read from SN-3 on")]
pub struct SettingWhy(Box<dyn Why>);

impl Why for Locked {
    fn kind(&self) -> &'static dyn ProblemKind {
        todo!("SN-3")
    }

    fn code(&self) -> ReasonCode {
        todo!("SN-3")
    }
}

impl Why for GlobalOnly {
    fn kind(&self) -> &'static dyn ProblemKind {
        todo!("SN-3")
    }

    fn code(&self) -> ReasonCode {
        todo!("SN-3")
    }
}

impl Why for DoesNotFit {
    fn kind(&self) -> &'static dyn ProblemKind {
        todo!("SN-3")
    }

    fn code(&self) -> ReasonCode {
        todo!("SN-3")
    }
}

impl Why for SettingWhy {
    fn kind(&self) -> &'static dyn ProblemKind {
        todo!("SN-3")
    }

    fn code(&self) -> ReasonCode {
        todo!("SN-3")
    }
}

impl Surface<'_> {
    /// THE one place the chain is built: [`LockHolds`], [`ProgramMayOverride`], [`FitsKind`], all of them. Asked for the
    /// element state (value `None`) AND before every write (value `Some`); a write runs only on `granted()`.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    pub fn writable(&self, _ask: &WriteAsk<'_>) -> Ruling<(), Reasons<SettingWhy>> {
        todo!("SN-3")
    }
}

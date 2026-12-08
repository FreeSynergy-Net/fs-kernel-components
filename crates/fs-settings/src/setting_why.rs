//! The reasons of the write rules: their codes, their problem kinds and the one type they travel in (SN-1).
//!
//! Pattern: Adapter ([`SettingWhy`]) + Value Object (codes and kinds as data).

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;

/// `settings.locked`
pub(crate) const LOCKED: ReasonCode = ReasonCode::fixed("settings.locked");
/// `settings.global-only`
pub(crate) const GLOBAL_ONLY: ReasonCode = ReasonCode::fixed("settings.global-only");
/// `settings.no-right`
pub(crate) const NO_RIGHT: ReasonCode = ReasonCode::fixed("settings.no-right");
/// `settings.shipped`
pub(crate) const SHIPPED: ReasonCode = ReasonCode::fixed("settings.shipped");
/// `settings.does-not-fit`
pub(crate) const DOES_NOT_FIT: ReasonCode = ReasonCode::fixed("settings.does-not-fit");

/// Pattern: Value Object – a problem kind of fs-settings as data: its key and its status.
pub(crate) struct SettingProblem {
    key: &'static str,
    status: Status,
}

impl Keyed for SettingProblem {
    fn key(&self) -> &str {
        self.key
    }
}

impl ProblemKind for SettingProblem {
    fn status(&self) -> Status {
        self.status
    }
}

/// 403: `Locked`, `GlobalOnly`, `NoRight`, `Shipped`.
pub(crate) static FORBIDDEN: SettingProblem = SettingProblem {
    key: "forbidden",
    status: Status::fixed(403),
};
/// 422: `DoesNotFit`.
pub(crate) static INVALID: SettingProblem = SettingProblem {
    key: "invalid",
    status: Status::fixed(422),
};

/// Pattern: Adapter – the reason of any write rule behind one type, so rules with different reasons can be chained
/// and a new rule needs no change here.
#[derive(Debug)]
pub struct SettingWhy(Box<dyn Why>);

impl SettingWhy {
    /// `reason` behind the one type.
    #[must_use]
    pub fn new<N: Why + 'static>(reason: N) -> Self {
        Self(Box::new(reason))
    }

    /// The reason itself.
    #[must_use]
    pub fn why(&self) -> &dyn Why {
        self.0.as_ref()
    }
}

impl Why for SettingWhy {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.0.kind()
    }

    fn code(&self) -> ReasonCode {
        self.0.code()
    }
}

/// Pattern: Value Object – the reason: this view may not write (a bot, a run, a claimed actor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRight;

impl Why for NoRight {
    fn kind(&self) -> &'static dyn ProblemKind {
        &FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        NO_RIGHT
    }
}

//! The person's answer per key whether programs may change it (new shape, signatures only: SN-1).
//!
//! Pattern: Value Object.

use std::collections::BTreeMap;

use crate::names::SettingKey;

/// Pattern: Value Object – the person's per-key answer "programs may change it" (default: may; data, not code).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgramRules {
    rules: BTreeMap<SettingKey, ProgramRule>,
}

/// Pattern: Value Object – the answer for one key. Closed two, one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramRule {
    /// A program may change it for itself.
    May,
    /// It is changed globally only.
    GlobalOnly,
}

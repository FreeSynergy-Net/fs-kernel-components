//! The person's answer per key whether programs may change it (new shape, signatures only: SN-1).
//!
//! Pattern: Value Object.

use std::collections::BTreeMap;

use crate::declare::Declaration;
use crate::names::SettingKey;

/// Pattern: Value Object – the person's per-key answer "programs may change it" (default: may; data, not code). Built
/// only from the person's rows, never from a program's declaration.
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

impl ProgramRule {
    /// The stricter of two answers (`GlobalOnly` wins): the only combination there is, so a floor cannot be weakened.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    #[must_use]
    pub fn stricter(self, _other: Self) -> Self {
        todo!("SN-3")
    }
}

impl ProgramRules {
    /// The person's answer for `key`; `May` when the person said nothing.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    #[must_use]
    pub fn rule(&self, _key: &SettingKey) -> ProgramRule {
        todo!("SN-3")
    }

    /// The declaration's floor (the field comes with SN-2), made stricter by [`Self::rule`]. Used by
    /// [`crate::ProgramMayOverride`] AND by [`crate::Stack`], so both always agree.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    #[must_use]
    pub fn for_declaration(&self, _d: &Declaration) -> ProgramRule {
        todo!("SN-3")
    }

    /// With the answer `rule` for `key` (for the rows adapter, SN-6).
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    #[must_use]
    pub fn with(self, _key: SettingKey, _rule: ProgramRule) -> Self {
        todo!("SN-3")
    }
}

impl FromIterator<(SettingKey, ProgramRule)> for ProgramRules {
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    fn from_iter<I: IntoIterator<Item = (SettingKey, ProgramRule)>>(_rows: I) -> Self {
        todo!("SN-3")
    }
}

//! The layer stack of one key as an object that owns its walk (new shape, signatures only: SN-1; the walk of
//! [`crate::resolve`] moves in with SN-4).
//!
//! Pattern: Value Object. Deviation: it carries behaviour (the walk), as "logic lives in the object" asks.

use fs_types::coded::Coded;

use crate::codes::SettingCode;
use crate::declare::Declaration;
use crate::program_rules::ProgramRules;
use crate::resolve::{Effective, Sources};

/// Pattern: Value Object – what went wrong on the way, each with `key` and `layer`.
#[derive(Clone, Debug, Default)]
#[expect(dead_code, reason = "SN-1 signatures: filled from SN-4 on")]
pub struct Problems(Vec<Coded<SettingCode>>);

/// Pattern: Value Object that owns its walk – the layer stack of one key. A program value under global-only stays
/// stored and is skipped, like a lock.
#[expect(dead_code, reason = "SN-1 signatures: read from SN-4 on")]
pub struct Stack<'a> {
    sources: Sources<'a>,
    rules: &'a ProgramRules,
}

impl<'a> Stack<'a> {
    /// The stack over what was read (`sources`) under the person's `rules`.
    #[must_use]
    pub fn new(sources: Sources<'a>, rules: &'a ProgramRules) -> Self {
        Self { sources, rules }
    }

    /// The effective value of `d`, and the problems met on the way.
    ///
    /// Not implemented yet (SN-4): calling it panics; nothing calls it.
    #[must_use]
    pub fn effective(&self, _d: &Declaration) -> (Effective, Problems) {
        todo!("SN-4")
    }
}

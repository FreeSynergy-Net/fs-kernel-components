//! What is asked about a write, and where the write goes (new shape, signatures only: SN-1).
//!
//! Pattern: Parameter Object ([`WriteAsk`]) + Value Object ([`WriteScope`]).

use fs_types::value_kind::Written;

use crate::names::{ProgramName, SettingKey};

/// Pattern: Parameter Object – what is asked: this key, in this scope, optionally with this new value.
///
/// OPEN (trait review SN-1R): the cut says `BasicValue`, which in fs-types is a `Sized` trait of typed values and no
/// type of a value; [`Written`] is what `ValueKind::check` takes.
#[expect(dead_code, reason = "SN-1 signatures: the rules of SN-3 read them")]
pub struct WriteAsk<'a> {
    key: &'a SettingKey,
    scope: &'a WriteScope,
    value: Option<&'a Written>,
}

impl<'a> WriteAsk<'a> {
    /// The question for `key` in `scope`; `value` is `None` when only the element state is asked.
    #[must_use]
    pub fn new(key: &'a SettingKey, scope: &'a WriteScope, value: Option<&'a Written>) -> Self {
        Self { key, scope, value }
    }
}

/// Pattern: Value Object – WHERE a change goes; given by the place the form was opened (Tell, don't ask), never chosen
/// by a button in a program. Replaces [`crate::Target`]. `Program(p)` also covers the keys of p's modules.
///
/// Closed by the user's rule; matched only in [`crate::Stack`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WriteScope {
    /// For everything (the settings program).
    Global,
    /// For this program only.
    Program(ProgramName),
}

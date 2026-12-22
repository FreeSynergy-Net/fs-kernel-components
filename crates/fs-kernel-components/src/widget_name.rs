//! The name of a widget of the block contract.
//!
//! Pattern: Value Object – the word a block names in its key `widget` (`FieldCard`, `CodeEditor`, `fs-components-kanban`), checked
//! once, so a registry never holds an unchecked string. Deviation: the rule is borrowed from `KindName` (case counts), because no
//! widget rule of its own exists yet; one naming rule for `widget` is a card in `CHECKLIST.md` (crate names and CamelCase mix today).

use std::fmt;

use fs_kernel_types::{CheckedName, KindName, TypeProblem};

/// Pattern: Value Object – the checked name of a widget.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetName(KindName);

impl CheckedName for WidgetName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        KindName::parse(text).map(Self)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for WidgetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

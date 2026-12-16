//! What a module declares about a frame kind.
//!
//! Pattern: Value Object – the kind word and the rule it is read by; the OWNER (the bound module) says which kinds exist, the
//! canvas has no list of its own.

use crate::{FrameKind, FrameRule};

/// Pattern: Value Object – one frame kind of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameKindDecl {
    kind: FrameKind,
    rule: FrameRule,
}

impl FrameKindDecl {
    /// A kind read by `rule`.
    #[must_use]
    pub fn new(kind: FrameKind, rule: FrameRule) -> Self {
        Self { kind, rule }
    }

    /// The kind word.
    #[must_use]
    pub fn kind(&self) -> &FrameKind {
        &self.kind
    }

    /// The rule.
    #[must_use]
    pub fn rule(&self) -> FrameRule {
        self.rule
    }
}

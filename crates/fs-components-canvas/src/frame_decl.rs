//! What a module declares about a frame kind.
//!
//! Pattern: Value Object – the kind word, the rule it is read by and the icon NAME; the OWNER (the bound module) says which
//! kinds exist and how each looks in the toolbox, the canvas has no list of its own.

use crate::{FrameKind, FrameRule, IconName};

/// Pattern: Value Object – one frame kind of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameKindDecl {
    kind: FrameKind,
    rule: FrameRule,
    icon: Option<IconName>,
}

impl FrameKindDecl {
    /// A kind read by `rule`.
    #[must_use]
    pub fn new(kind: FrameKind, rule: FrameRule) -> Self {
        Self {
            kind,
            rule,
            icon: None,
        }
    }

    /// The same kind with the icon the owner names for it (freedesktop name, looked up in the icon set).
    #[must_use]
    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The icon the owner names; `None` = the default of `data/tools.toml`.
    #[must_use]
    pub fn icon(&self) -> Option<&IconName> {
        self.icon.as_ref()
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

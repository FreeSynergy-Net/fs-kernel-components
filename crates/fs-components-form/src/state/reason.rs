//! Why a state holds.
//!
//! Pattern: Adapter – any `Why` of the decision standard plus the named text a person reads.
//! This is the point of contact with the door: its `Denied` is turned into a [`Reason`] by `Ruling::map_no`.

use fs_components_commands::TextKey;
use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

/// Pattern: Value Object – the yes of a decider about an aspect; it carries nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed;

/// Pattern: Value Object – a no with its words: what the tooltip, the notice and the screen reader say.
#[derive(Clone)]
pub struct Reason {
    kind: &'static dyn ProblemKind,
    code: ReasonCode,
    text: TextKey,
}

impl Reason {
    /// The reason of `why`, worded by the text named `text`.
    #[must_use]
    pub fn new(why: &dyn Why, text: TextKey) -> Self {
        Self {
            kind: why.kind(),
            code: why.code(),
            text,
        }
    }

    /// The name of the words.
    #[must_use]
    pub fn text(&self) -> &TextKey {
        &self.text
    }
}

impl Why for Reason {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.kind
    }

    fn code(&self) -> ReasonCode {
        self.code.clone()
    }
}

impl std::fmt::Debug for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reason")
            .field("code", &self.code)
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

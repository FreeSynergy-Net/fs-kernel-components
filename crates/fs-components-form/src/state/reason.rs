//! Why a state holds.
//!
//! Pattern: Adapter – any `Why` of the decision standard plus the named text a person reads.
//! This is the point of contact with the door: its `Denied` is turned into a [`Reason`] by `Ruling::map_no`.

use fs_components_commands::TextKey;
use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;

/// Pattern: Value Object – the yes of a decider about an aspect; it carries nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed;

/// The problem kind of [`Reason::no_say`].
struct NoSay;

impl Keyed for NoSay {
    fn key(&self) -> &'static str {
        "no-say"
    }
}

impl ProblemKind for NoSay {
    fn status(&self) -> Status {
        Status::fixed(403)
    }
}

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

    /// The reason when nobody had a say (Null Object): kind `no-say` (403), text `state.no-say`
    /// ("nobody said you may change this").
    #[must_use]
    pub fn no_say() -> Self {
        Self {
            kind: &NoSay,
            code: ReasonCode::fixed("no-say"),
            text: TextKey::new("state.no-say"),
        }
    }

    /// The name of the words.
    #[must_use]
    pub fn text(&self) -> &TextKey {
        &self.text
    }
}

/// Equal by the key of the kind, the code and the text.
impl PartialEq for Reason {
    fn eq(&self, other: &Self) -> bool {
        self.kind.key() == other.kind.key() && self.code == other.code && self.text == other.text
    }
}

impl Eq for Reason {}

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

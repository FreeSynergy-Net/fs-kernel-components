//! `partial-notice` (the model): the note above a result that is not whole: "2 of 9 could not be shown", the names of what is
//! missing and an action to try those again. The drawing lives in `fs-components-core`.
//!
//! Pattern: Builder. A warning, never an error: what is there is shown and usable. Every missing name is listed (the caller passes
//! the few that matter; a long list is its choice). The sentence and the label of the button are the caller's words; no toolkit type.

use std::sync::Arc;

/// What the retry button of a notice runs.
pub type RetryHandler = Arc<dyn Fn() + Send + Sync>;

/// The notice.
#[derive(Clone)]
pub struct PartialNotice {
    id: String,
    lead: String,
    missing: Vec<String>,
    retry: Option<(String, RetryHandler)>,
}

impl PartialNotice {
    /// A notice with the sentence `lead` ("2 of 9 could not be shown"); `missing` are the names of what is missing (a calendar, a
    /// source).
    pub fn new(lead: &str, missing: &[String]) -> Self {
        Self {
            id: "partial-notice".to_owned(),
            lead: lead.to_owned(),
            missing: missing.to_vec(),
            retry: None,
        }
    }

    /// The prefix of the ids of the parts.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// The "Try again" button with `label`, running `handler`.
    #[must_use]
    pub fn retry(mut self, label: &str, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.retry = Some((label.to_owned(), Arc::new(handler)));
        self
    }

    /// The sentence.
    pub fn lead(&self) -> &str {
        &self.lead
    }

    /// The prefix of the ids of the parts.
    pub fn id_prefix(&self) -> &str {
        &self.id
    }

    /// The names of what is missing, in the order given.
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// The label and the handler of the retry button, if there is one.
    pub fn retry_action(&self) -> Option<(&str, &RetryHandler)> {
        self.retry
            .as_ref()
            .map(|(label, act)| (label.as_str(), act))
    }
}

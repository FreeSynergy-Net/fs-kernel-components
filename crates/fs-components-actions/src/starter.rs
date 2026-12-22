//! The port a press goes out through.
//!
//! Pattern: Strategy (port) - ONE method; the host wires it to the workflow runner (`fs-workflow-run`, under the caller's own link). The
//! component never depends on a module crate and never names a command: it hands over the workflow the offer names.

use fs_kernel_interfaces::object::OffersScope;
use fs_types::ObjectName;
use fs_types::contract_name::WorkflowName;

/// Pattern: Value Object - what to start: the workflow an offer named, and what it works on (a kind, and a record of it or none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    workflow: WorkflowName,
    on: OffersScope,
}

impl Start {
    /// Start `workflow` on `on`.
    #[must_use]
    pub fn new(workflow: WorkflowName, on: OffersScope) -> Self {
        Self { workflow, on }
    }

    /// The workflow.
    #[must_use]
    pub fn workflow(&self) -> &WorkflowName {
        &self.workflow
    }

    /// The kind and record it works on.
    #[must_use]
    pub fn on(&self) -> &OffersScope {
        &self.on
    }
}

/// Pattern: Value Object - what a start came to, to show. Texts are NAMES of text objects, never sentences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran to its end; the text to show.
    Done(ObjectName),
    /// The runner or the door refused; the text that says why.
    Refused(ObjectName),
    /// It runs on (a form is open, a person is asked, another person must approve); nothing to show yet.
    Waiting,
}

/// Pattern: Strategy - starts a workflow and says how it went. The host implements it over the runner; a press never waits for
/// a long run (it answers [`Outcome::Waiting`] and the run tells its end by its own way).
pub trait ActionStarter {
    /// Start `start`.
    fn start(&self, start: &Start) -> Outcome;
}

//! The port a press goes out through.
//!
//! Pattern: Strategy (port) - ONE async method; the host wires it to the workflow runner (`fs-workflow-run`, under the caller's own link).
//! The component never depends on a module crate and never names a command: it hands over the workflow the offer names. The future is
//! a boxed local one, like the runner's; the component never awaits it on the UI thread, the host's runtime drives it.

use std::future::Future;
use std::pin::Pin;

use fs_kernel_interfaces::object::OffersScope;
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::WorkflowName;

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
    /// The run is paused until a PERSON acts (a step form is open, another person must approve). Never "it takes long": a run that
    /// is merely busy is the PENDING state of the bar, not an outcome.
    Waiting,
}

/// What a start answers once awaited.
pub type StartReply<'a> = Pin<Box<dyn Future<Output = Outcome> + 'a>>;

/// Pattern: Strategy - starts a workflow and answers how it ended. A refusal is the DOOR's reason ([`Outcome::Refused`]): an offer
/// is never a permission, the door decides again at invoke.
pub trait ActionStarter {
    /// Start `start`.
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a>;
}

//! The port a press goes out through.
//!
//! Pattern: Strategy (port) - ONE async method; the host wires it to the workflow runner (`fs-workflow-run`, under the caller's own link).
//! The component never depends on a module crate and never names a command: it hands over the workflow the offer names. The future is
//! a boxed local one, like the runner's; the component never awaits it on the UI thread, the host's runtime drives it.

use std::future::Future;
use std::pin::Pin;

use fs_kernel_interfaces::decision::NeedKey;
use fs_kernel_interfaces::module::{Applied, RecordId, Refusal, RevisionToken, Value};
use fs_kernel_interfaces::object::OffersScope;
use fs_kernel_types::SecretId;
use fs_kernel_types::contract_name::{CommandWord, WorkflowName};

/// Pattern: Value Object - what to start: the workflow an offer named, what it works on (a kind, and a record of it or none) and the
/// TYPED arguments of the write: the command word, the values (kernel [`Value`]s keyed by field), a secret only as its [`SecretId`],
/// and the revision the caller saw (the conflict guard).
///
/// There is NO digest field and no method that takes one: the gate recomputes the `ArgsDigest` from the arguments it receives, so a
/// consent binds the exact values that run. No `Default`, no `Clone`: the fields are private, a start is built through [`Start::new`]
/// and the `with_` methods, and handed to the starter by reference once.
///
/// ```compile_fail
/// let _ = fs_components_actions::Start::default();
/// ```
///
/// A secret field takes a `SecretId` only, and no method takes a digest:
///
/// ```compile_fail
/// use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
/// let on = fs_kernel_interfaces::object::OffersScope::of_kind(KindName::parse("workflow").unwrap());
/// let word = CommandWord::parse("update").unwrap();
/// let flow = WorkflowName::parse("object.update.direct").unwrap();
/// let _ = fs_components_actions::Start::new(flow, on, word).with_secret("password", "cleartext");
/// ```
///
/// ```compile_fail
/// use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
/// let on = fs_kernel_interfaces::object::OffersScope::of_kind(KindName::parse("workflow").unwrap());
/// let word = CommandWord::parse("update").unwrap();
/// let flow = WorkflowName::parse("object.update.direct").unwrap();
/// let _ = fs_components_actions::Start::new(flow, on, word).with_digest([0u8; 32]);
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Start {
    workflow: WorkflowName,
    on: OffersScope,
    command: CommandWord,
    values: Vec<Value>,
    secrets: Vec<(String, SecretId)>,
    expected: Option<RevisionToken>,
}

impl Start {
    /// Start `workflow` on `on` with the command `command` and no arguments yet.
    #[must_use]
    pub fn new(workflow: WorkflowName, on: OffersScope, command: CommandWord) -> Self {
        Self {
            workflow,
            on,
            command,
            values: Vec::new(),
            secrets: Vec::new(),
            expected: None,
        }
    }

    /// Add the value of one field (a kernel [`Value`]: field name and canonical text).
    #[must_use]
    pub fn with_value(mut self, value: Value) -> Self {
        self.values.push(value);
        self
    }

    /// Add a secret field: ONLY its vault reference, never a cleartext value (there is no way to pass a string here).
    #[must_use]
    pub fn with_secret(mut self, field: &str, reference: SecretId) -> Self {
        self.secrets.push((field.to_owned(), reference));
        self
    }

    /// The revision the caller saw (the compare-and-set guard); without it the write is not guarded.
    #[must_use]
    pub fn with_expected_revision(mut self, revision: RevisionToken) -> Self {
        self.expected = Some(revision);
        self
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

    /// The command word.
    #[must_use]
    pub fn command(&self) -> &CommandWord {
        &self.command
    }

    /// The values, in the order given.
    #[must_use]
    pub fn values(&self) -> &[Value] {
        &self.values
    }

    /// The secret fields: field name and vault reference.
    #[must_use]
    pub fn secrets(&self) -> &[(String, SecretId)] {
        &self.secrets
    }

    /// The revision the caller saw, if given.
    #[must_use]
    pub fn expected_revision(&self) -> Option<&RevisionToken> {
        self.expected.as_ref()
    }
}

/// Pattern: Value Object - what a start came to. Every payload is a KERNEL type; this crate names them and defines no answer type.
/// Build through [`Outcome::done`], [`Outcome::refused`], [`Outcome::waiting`]; match with `..` (the variants are `non_exhaustive`).
///
/// No `Default`. A value of a field never travels in an outcome: the display re-reads values through the normal read path, so what
/// the seat's sight hides stays hidden.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// It ran to its end; ONLY the made record id and the new revision ([`Made`]), by type: the kernel's whole answer (origin, time,
    /// scopes) never leaves this crate, so a display cannot reach it.
    ///
    /// ```compile_fail
    /// fn origin(outcome: fs_components_actions::Outcome) {
    ///     if let fs_components_actions::Outcome::Done { made, .. } = outcome {
    ///         let _ = made.change;
    ///     }
    /// }
    /// ```
    #[non_exhaustive]
    Done {
        /// The made record and the new revision.
        made: Made,
    },
    /// The door or the gate refused: the kernel's typed refusal. A record the person may not see and a record that is not there
    /// come as the SAME refusal (the gate builds it; floor 2); a conflict is the conflict kind of the refusal.
    #[non_exhaustive]
    Refused {
        /// The refusal.
        code: Box<Refusal>,
    },
    /// The run is paused until a PERSON acts; `need` is the key of what it waits for (never another person's identity). A run that
    /// is merely busy is the PENDING state of the bar, not an outcome.
    #[non_exhaustive]
    Waiting {
        /// The need key.
        need: NeedKey,
    },
}

impl Outcome {
    /// The write is done.
    #[must_use]
    pub fn done(answer: Applied) -> Self {
        Self::Done {
            made: Made {
                id: RecordId::parse(&answer.record),
                revision: answer
                    .change
                    .and_then(|change| RevisionToken::from_wire_text(&change.revision)),
            },
        }
    }

    /// The write was refused.
    #[must_use]
    pub fn refused(code: Refusal) -> Self {
        Self::Refused {
            code: Box::new(code),
        }
    }

    /// The run waits for `need`.
    #[must_use]
    pub fn waiting(need: NeedKey) -> Self {
        Self::Waiting { need }
    }

    /// The record a done write made or changed; `None` when not done or the write points at no record (a delete).
    #[must_use]
    pub fn made_record(&self) -> Option<&RecordId> {
        match self {
            Self::Done { made, .. } => made.id.as_ref(),
            _ => None,
        }
    }

    /// The revision after a done write; `None` when not done or no change was recorded.
    #[must_use]
    pub fn new_revision(&self) -> Option<&RevisionToken> {
        match self {
            Self::Done { made, .. } => made.revision.as_ref(),
            _ => None,
        }
    }

    /// The CURRENT revision a conflict names: the revision of the change that came in between. `None` for every other outcome, and
    /// for a conflict the gate left without it: the gate fills it only for a reader who may see the record (floor 2), so a person
    /// who may not see it gets the same refusal as for a record that is not there, with no revision.
    #[must_use]
    pub fn current_revision(&self) -> Option<&str> {
        match self {
            Self::Refused { code, .. } => code.clash().map(|clash| clash.by.revision.as_str()),
            _ => None,
        }
    }
}

/// Pattern: Value Object - what a done write made: the record id and the new revision, parsed once from the kernel's answer at
/// [`Outcome::done`]. Private fields, no `Default`, no `Clone`: no field value, origin or scope travels with it. Either part is
/// `None` when the kernel's answer has none (a delete points at no record; a write with no recorded change has no revision).
///
/// ```compile_fail
/// fn field(made: fs_components_actions::Made) {
///     let _ = made.id;
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Made {
    id: Option<RecordId>,
    revision: Option<RevisionToken>,
}

impl Made {
    /// The record.
    #[must_use]
    pub fn record(&self) -> Option<&RecordId> {
        self.id.as_ref()
    }

    /// The new revision.
    #[must_use]
    pub fn revision(&self) -> Option<&RevisionToken> {
        self.revision.as_ref()
    }
}

/// What a start answers once awaited.
pub type StartReply<'a> = Pin<Box<dyn Future<Output = Outcome> + 'a>>;

/// Pattern: Strategy - starts a workflow and answers how it ended. A refusal is the DOOR's reason ([`Outcome::Refused`]): an offer
/// is never a permission, the door decides again at invoke.
pub trait ActionStarter {
    /// Start `start`.
    fn start<'a>(&'a self, start: &'a Start) -> StartReply<'a>;
}

//! The input of a field of the kind `Secret`: the entry, and the id it got back from the vault.
//!
//! Pattern: Adapter (`SecretInput` of `fs-components-fields` behind the same `ValueInput` as every other kind) over the port
//! `SecretSink`. The dialog's state never holds the text: a submit moves it out of the entry into the sink (`deposit`), and what stays
//! is the `SecretId`, which is what `value` gives (as `WriteValue::Secret`). Text and id never meet in one value.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_fields::{OnTyped, SecretInput};
use fs_components_form::form_write::{WriteRefused, WriteValue};
use fs_components_form::secret::SecretSink;
use fs_types::SecretId;

use fs_components_form::ask::AskRefused;

use super::groups::FieldGroups;
use super::input::Ctx;
use super::state::{entries, lock};

/// A secret input: the entry and the vault entry it was handed to.
#[derive(Clone)]
pub(super) struct SecretBody {
    pub(super) entry: SecretInput,
    held: Arc<Mutex<Option<SecretId>>>,
}

impl SecretBody {
    /// An empty entry with the id `id`; a typed character tells the dialog (`typed`) that something changed, never what.
    pub(super) fn new(id: &str, ctx: &Ctx, typed: OnTyped) -> Self {
        Self {
            entry: SecretInput::new(ctx.look, Arc::clone(&ctx.say), Some(id), Some(typed)),
            held: Arc::default(),
        }
    }

    /// Nothing is typed and nothing was handed over.
    pub(super) fn is_blank(&self) -> bool {
        self.entry.is_blank() && self.id().is_none()
    }

    fn id(&self) -> Option<SecretId> {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The value for the argument: the id, when the text was handed over.
    pub(super) fn value(&self) -> Option<WriteValue> {
        self.id().map(WriteValue::Secret)
    }

    /// Hand what is typed to the sink and keep the id. Nothing typed: nothing happens (an earlier id stays).
    pub(super) fn deposit(&self, sink: &dyn SecretSink) -> Result<(), WriteRefused> {
        let Some(typed) = self.entry.take() else {
            return Ok(());
        };
        let id = sink.submit(typed)?;
        if let Some(old) = self
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(id)
        {
            sink.discard(old);
        }
        Ok(())
    }

    /// The dialog is left: the sink may remove what it took.
    pub(super) fn discard(&self, sink: &dyn SecretSink) {
        if let Some(id) = self
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            sink.discard(id);
        }
    }
}

impl super::input::ValueInput {
    /// Hand the typed text of a secret input to the sink; any other input has nothing to hand over.
    pub(super) fn deposit(&self, sink: &dyn SecretSink) -> Result<(), WriteRefused> {
        match &self.body {
            super::input::Body::Secret(s) => s.deposit(sink),
            _ => Ok(()),
        }
    }

    /// The dialog is left: a secret input lets the sink drop what it took.
    pub(super) fn discard(&self, sink: &dyn SecretSink) {
        if let super::input::Body::Secret(s) = &self.body {
            s.discard(sink);
        }
    }
}

impl FieldGroups {
    /// Hand every typed secret to the vault's port, before `values`: the typed text moves out of its entry into the sink and what the
    /// arguments carry is the `SecretId` it gave back. The first refusal is returned as the dialog's refusal (at its field); the text
    /// of a refused secret is gone, the reader types it again.
    ///
    /// # Errors
    /// The refusal of the sink, at the field it belongs to.
    pub fn deposit_secrets(&self) -> Result<(), AskRefused> {
        for e in entries(&self.nodes) {
            e.deposit(&self.ctx).map_err(|r| AskRefused {
                field: Some(e.field.name.clone()),
                reason: r.code,
            })?;
        }
        Ok(())
    }

    /// The dialog is left without sending: the sink may remove the secrets it took.
    pub fn discard_secrets(&self) {
        for e in entries(&self.nodes) {
            lock(&e.inputs)
                .iter()
                .for_each(|i| i.discard(&*self.ctx.secrets));
        }
    }
}

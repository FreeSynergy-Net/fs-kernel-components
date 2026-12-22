//! The input of a field of the kind `Secret`: the entry, and the id it got back from the vault.
//!
//! Pattern: Adapter (`SecretInput` of `fs-components-fields` behind the same `ValueInput` as every other kind) over the port
//! `SecretSink`. The dialog's state never holds the text: a submit moves it out of the entry into the sink (`deposit`), and what stays
//! is the `SecretId`, which is what `value` gives (as `WriteValue::Secret`). Text and id never meet in one value.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_fields::{OnTyped, SecretInput};
use fs_components_form::form_write::{WriteRefused, WriteValue};
use fs_components_form::secret::SecretSink;
use fs_kernel_types::SecretId;

use fs_components_form::ask::AskRefused;

use super::groups::FieldGroups;
use super::input::Ctx;
use super::state::{entries, lock};

/// The vault entry a secret input handed its text to, and the sink that has to remove it again.
///
/// Pattern: Guard (RAII) - when the last holder is dropped while the id is still held (the dialog was closed by any way that does
/// not hand the id on), the sink is told to `discard` it. A hand-over to the host (`release`) empties the guard first.
struct Held {
    id: Mutex<Option<SecretId>>,
    sink: Arc<dyn SecretSink>,
}

impl Held {
    fn slot(&self) -> std::sync::MutexGuard<'_, Option<SecretId>> {
        self.id.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(id) = self
            .id
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            self.sink.discard(id);
        }
    }
}

/// A secret input: the entry and the vault entry it was handed to.
#[derive(Clone)]
pub(super) struct SecretBody {
    pub(super) entry: SecretInput,
    held: Arc<Held>,
}

impl SecretBody {
    /// An empty entry with the id `id`; a typed character tells the dialog (`typed`) that something changed, never what.
    pub(super) fn new(id: &str, ctx: &Ctx, typed: OnTyped) -> Self {
        Self {
            entry: SecretInput::new(ctx.look, Arc::clone(&ctx.say), Some(id), Some(typed)),
            held: Arc::new(Held {
                id: Mutex::new(None),
                sink: Arc::clone(&ctx.secrets),
            }),
        }
    }

    /// Nothing is typed and nothing was handed over.
    pub(super) fn is_blank(&self) -> bool {
        self.entry.is_blank() && self.id().is_none()
    }

    fn id(&self) -> Option<SecretId> {
        *self.held.slot()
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
        if let Some(old) = self.held.slot().replace(id) {
            sink.discard(old);
        }
        Ok(())
    }

    /// The dialog is left: the sink may remove what it took.
    pub(super) fn discard(&self, sink: &dyn SecretSink) {
        if let Some(id) = self.held.slot().take() {
            sink.discard(id);
        }
    }

    /// The host took the id: it owns the vault entry now, nothing is discarded any more (the entry is empty and blank again).
    pub(super) fn release(&self) {
        self.held.slot().take();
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

    /// The host took the ids: the input lets go of them without a discard.
    pub(super) fn release(&self) {
        if let super::input::Body::Secret(s) = &self.body {
            s.release();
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

    /// The host took the values: it owns the vault entries now (the dialog lets go without a discard).
    pub fn release_secrets(&self) {
        for e in entries(&self.nodes) {
            lock(&e.inputs)
                .iter()
                .for_each(super::input::ValueInput::release);
        }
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use fs_components_form::form_write::WriteRefused;
    use fs_components_form::secret::TypedSecret;
    use fs_kernel_types::ObjectId;

    use super::*;

    #[derive(Default)]
    struct Counting(AtomicUsize);

    impl SecretSink for Counting {
        fn submit(&self, _typed: TypedSecret) -> Result<SecretId, WriteRefused> {
            Ok(SecretId::new(ObjectId([1; 16])))
        }
        fn discard(&self, _id: SecretId) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn held(sink: &Arc<Counting>) -> Held {
        Held {
            id: Mutex::new(Some(SecretId::new(ObjectId([1; 16])))),
            sink: Arc::clone(sink) as Arc<dyn SecretSink>,
        }
    }

    #[test]
    fn a_dropped_guard_discards_what_it_still_holds() {
        let sink = Arc::new(Counting::default());
        drop(held(&sink));
        assert_eq!(sink.0.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_released_guard_discards_nothing() {
        let sink = Arc::new(Counting::default());
        let guard = held(&sink);
        guard.slot().take();
        drop(guard);
        assert_eq!(sink.0.load(Ordering::SeqCst), 0);
    }
}

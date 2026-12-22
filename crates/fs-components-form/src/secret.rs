//! The port a typed secret leaves through: straight from the entry to the vault, never through form state.
//!
//! Pattern: Port (trait, implemented by the HOST) with a Null object ([`NoSecretSink`]: no vault, every secret refused). The typed
//! text is a [`TypedSecret`] (the zeroizing `fs_kernel_types::Secret`: no `Debug` that shows it, no `Clone`, no `PartialEq`, no `serde`); what
//! stays behind in the form is the [`SecretId`] the sink returns, and a marker. Nothing else of this crate ever holds the text.

use fs_kernel_types::{Secret, SecretId};

use crate::form_write::{UNSUPPORTED, WriteRefused};

/// What a person typed into a secret entry: wiped from memory when dropped, never printed.
///
/// ```
/// let typed: fs_components_form::secret::TypedSecret = fs_kernel_types::Secret::new("hunter2".to_owned());
/// assert_eq!(format!("{typed:?}"), "Secret(<hidden>)");
/// ```
pub type TypedSecret = Secret<String>;

/// Where a typed secret goes: the vault's input port, behind the host.
pub trait SecretSink: Send + Sync {
    /// Take the typed secret into the vault and say which entry it is now. The component keeps ONLY the id.
    ///
    /// # Errors
    /// A [`WriteRefused`] (a code) when the vault does not take it; the text is gone either way (the reader types it again).
    fn submit(&self, typed: TypedSecret) -> Result<SecretId, WriteRefused>;

    /// The reader left the dialog after `id` was taken: the host may remove the entry again. Default: nothing.
    fn discard(&self, _id: SecretId) {}
}

/// No vault: every secret is refused (`unsupported`), nothing is kept.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSecretSink;

impl SecretSink for NoSecretSink {
    fn submit(&self, _typed: TypedSecret) -> Result<SecretId, WriteRefused> {
        Err(WriteRefused::new(UNSUPPORTED))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_vault_refuses_and_a_typed_secret_prints_nothing() {
        let typed: TypedSecret = Secret::new("CANARY".to_owned());
        assert!(!format!("{typed:?}").contains("CANARY"));
        let refused = NoSecretSink.submit(typed).expect_err("refused");
        assert_eq!(refused.code, UNSUPPORTED);
    }
}

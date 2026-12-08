//! The permission object of a write and the ways of a [`Surface`] that make and take it (new shape, signatures only:
//! SN-1; bodies in SN-3).
//!
//! Pattern: Typestate (token).

use fs_kernel_decision::{Reasons, Ruling};
use fs_types::coded::Coded;
use fs_types::value_kind::Canonical;

use crate::access::Surface;
use crate::codes::SettingCode;
use crate::names::SettingKey;
use crate::setting_why::SettingWhy;
use crate::settings::{Change, Settings};
use crate::write_ask::{WriteAsk, WriteScope};

/// Pattern: Value Object – the checked change a write carries out.
#[expect(dead_code, reason = "SN-1 signatures: made and read from SN-3 on")]
pub(crate) enum Settled {
    /// This canonical value.
    Set(Canonical),
    /// Follow the layer below again.
    Reset,
}

/// Pattern: Typestate (token) – this ONE change of this key in this scope may be written. Made only by
/// [`Surface::writable`]; not `Clone`, not `Default`, no public constructor, consumed by the write.
#[must_use = "the go-ahead is what the write takes"]
pub struct Writable {
    key: SettingKey,
    scope: WriteScope,
    #[expect(dead_code, reason = "SN-1 signatures: read by the write from SN-3 on")]
    settled: Settled,
}

impl Writable {
    /// The key that may be written.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        &self.key
    }

    /// The scope it may be written in.
    #[must_use]
    pub fn scope(&self) -> &WriteScope {
        &self.scope
    }
}

impl Surface<'_> {
    /// The element state of `key` in `scope`; nothing to write. Asks the one chain of [`Self::writable`]: the door facts
    /// first (a key the actor does not see: `Nothing`; a view that may not write: `NoRight`), then [`crate::LockHolds`],
    /// [`crate::ProgramMayOverride`], [`crate::FitsKind`], all of them, every reason kept.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    pub fn editable(
        &self,
        _key: &SettingKey,
        _scope: &WriteScope,
    ) -> Ruling<(), Reasons<SettingWhy>> {
        todo!("SN-3")
    }

    /// THE one place the chain is built. The same chain for a change; a yes carries the only thing a write accepts. A
    /// state ask answers like [`Self::editable`], but is never `Yes`: `Nothing`.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    pub fn writable(&self, _ask: &WriteAsk<'_>) -> Ruling<Writable, Reasons<SettingWhy>> {
        todo!("SN-3")
    }

    /// Writes exactly the token's key, scope and checked value. Takes over the name `save` when the old
    /// [`Self::save`] is gone.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    ///
    /// # Errors
    /// As [`Settings::save_writable`].
    pub fn save_writable(&self, _go: Writable) -> Result<Vec<Change>, Coded<SettingCode>> {
        todo!("SN-3")
    }
}

impl Settings {
    /// Writes exactly the token's key, scope and checked value; asks [`crate::LockHolds`] again inside the store's
    /// one-writer step, so a lock set in between wins. Takes over the name `save` when the old [`Settings::save`] (which
    /// will ask [`Surface::writable`] itself) is gone.
    ///
    /// Not implemented yet (SN-3): calling it panics; nothing calls it.
    ///
    /// # Errors
    /// `locked`; the store's `write-failed`/`no-folder`. Nothing changed then.
    pub fn save_writable(&self, _go: Writable) -> Result<Vec<Change>, Coded<SettingCode>> {
        todo!("SN-3")
    }
}

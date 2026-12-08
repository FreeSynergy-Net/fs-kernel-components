//! Loading a long set in pages.
//!
//! Pattern: Mixin over a State object – cursor, total and the position live in [`Paging`].

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::Told;
use crate::component::{Mounted, word_name};
use crate::load_state::Load;

word_name!(
    /// Where a page starts, as the source wrote it.
    Cursor
);

/// Pattern: Value Object – how many there are in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Total {
    /// The source knows.
    Known(usize),
    /// It does not say.
    Unknown,
}

/// Pattern: State – how far a set is loaded.
pub trait Paging: Send + Sync {
    /// Where loading stands (loading, partial, done).
    fn load(&self) -> Load;

    /// How many in all.
    fn total(&self) -> Total;

    /// Load the next page; `NotYet` while it is under way.
    fn load_more(&self) -> Told;
}

/// Pattern: Mixin over a State object – paging.
pub trait Pages: Mounted {
    /// The ONE accessor a component writes.
    fn paging(&self) -> &dyn Paging;

    /// Load the next page.
    fn load_more(&self) -> Told {
        self.paging().load_more()
    }
}

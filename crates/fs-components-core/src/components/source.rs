//! Where packages come from.
//!
//! Pattern: Strategy – one object per way of bringing packages (linked now; a directory of data components later).

use std::sync::Arc;

use super::ComponentPackage;

/// Pattern: Strategy – "fill the registry": the packages this source brings. A kind of the SOURCE contract of `fs-kernel-catalogs`
/// (`SourceFeed`, `SourceTrust`); it has the same shape (a source brings, trust is asked before), the link to that crate is a card
/// in `CHECKLIST.md` (not a dependency of this layer today). A source never registers itself.
pub trait ComponentSource: Send + Sync {
    /// The packages of this source.
    fn packages(&self) -> Vec<Arc<dyn ComponentPackage>>;
}

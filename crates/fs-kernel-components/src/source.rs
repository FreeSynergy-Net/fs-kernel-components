//! Where packages come from.
//!
//! Pattern: Strategy – one object per way of bringing packages (compiled in now; a directory of data components later).

/// Pattern: Strategy – "fill the registry": the packages this source brings. It is its own small trait, not a kind of the catalogs'
/// `SourceFeed` (a compiled-in list scans no place). The later directory source is a kind of THIS trait, built from `SourceFeed`
/// and `SourceTrust` (trust asked before packages); the dependency on `fs-kernel-catalogs` comes only with that kind. A source never
/// registers itself.
pub trait ComponentSource<P>: Send + Sync {
    /// The packages of this source.
    fn packages(&self) -> Vec<P>;
}

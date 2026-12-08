//! A kind of owner as an object in a registry (new shape, signatures only: SN-1; it takes over from
//! [`crate::OwnerKind`] with SN-9).
//!
//! Pattern: Strategy in a Registry.

use fs_kernel_registry::Keyed;

/// Pattern: Value Object – the first part of every key of one kind of owner (`fs`, `module`, `program`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyPrefix(String);

/// Pattern: Value Object – the installed root of the packages of one kind of owner.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstalledRoot(String);

/// Pattern: Strategy in a Registry – a kind of owner (framework, module, program, theme, frontend, motion, sound …):
/// its key prefix and its installed root are shipped DATA; a new kind = a new entry. Replaces the `OwnerKind` matches.
pub trait OwnerKindOf: Keyed + Send + Sync {
    /// The first part of every key of this kind.
    fn prefix(&self) -> &KeyPrefix;

    /// Where the packages of this kind are installed.
    fn root(&self) -> &InstalledRoot;
}

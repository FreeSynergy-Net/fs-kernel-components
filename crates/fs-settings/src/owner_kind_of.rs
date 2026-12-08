//! A kind of owner as an object in a registry (new shape, signatures only: SN-1; it takes over from
//! [`crate::OwnerKind`] with SN-9).
//!
//! Pattern: Strategy in a Registry.

use std::fmt;
use std::path::{Path, PathBuf};

use fs_kernel_registry::Keyed;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

/// Pattern: Value Object – the first part of every key of one kind of owner (`fs`, `module`, `program`): one lower-case
/// word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyPrefix(String);

impl CheckedName for KeyPrefix {
    /// Not implemented yet (SN-9): calling it panics; nothing calls it.
    fn parse(_text: &str) -> Result<Self, TypeProblem> {
        todo!("SN-9")
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object – the installed root of the packages of one kind of owner: an absolute path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstalledRoot(PathBuf);

impl InstalledRoot {
    /// The root `path`.
    ///
    /// Not implemented yet (SN-9): calling it panics; nothing calls it.
    ///
    /// # Errors
    /// `path` is not absolute.
    pub fn parse(_path: &Path) -> Result<Self, TypeProblem> {
        todo!("SN-9")
    }

    /// The path, for the outer edge.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Pattern: Strategy in a Registry – a kind of owner (framework, module, program, theme, frontend, motion, sound …):
/// its key prefix and its installed root are shipped DATA; a new kind = a new entry. Replaces the `OwnerKind` matches.
pub trait OwnerKindOf: Keyed + Send + Sync {
    /// The first part of every key of this kind.
    fn prefix(&self) -> &KeyPrefix;

    /// Where the packages of this kind are installed.
    fn root(&self) -> &InstalledRoot;
}

/// Pattern: Value Object – a kind of owner as shipped data (read with SN-9).
pub struct ShippedOwnerKind {
    key: String,
    prefix: KeyPrefix,
    root: InstalledRoot,
}

impl Keyed for ShippedOwnerKind {
    fn key(&self) -> &str {
        &self.key
    }
}

impl OwnerKindOf for ShippedOwnerKind {
    fn prefix(&self) -> &KeyPrefix {
        &self.prefix
    }

    fn root(&self) -> &InstalledRoot {
        &self.root
    }
}

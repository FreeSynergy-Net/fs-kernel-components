//! Themes found by name: the contract lives in `fs-kernel-catalogs` (interfaces 0.7.2), re-exported here under the old names.
//!
//! Pattern: Adapter (re-export) - [`ThemeRegistry`], [`ThemeRef`], [`ThemeKind`], [`Origin`], [`ThemeFile`], [`ThemeError`],
//! [`Layered`], [`MemoryRegistry`], [`Resolution`] and [`StyleName`] (the name of ONE set: no origin, no list; not the
//! `StyleName` of the crate root, which may carry an origin) are the catalog's own; the folder reader ([`crate::FolderRegistry`]),
//! the built-in table and the readers stay in this crate. Changed shape against the old copy: names are `StyleName`s,
//! `ThemeRef::parse` is fallible, `ThemeKind::key`/`from_key` and `Origin::key` are `word`/`from_word`.

pub use fs_kernel_catalogs::themes::{
    Layered, MemoryRegistry, Origin, Resolution, StyleName, ThemeError, ThemeFile, ThemeKind,
    ThemeRef, ThemeRegistry,
};

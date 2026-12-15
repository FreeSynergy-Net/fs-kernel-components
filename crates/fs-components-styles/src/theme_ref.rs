//! The key of a theme (`soft`, `soft@system`, `soft@user`). The contract is in `fs-kernel-catalogs`; this path stays.
//!
//! Pattern: Adapter (re-export), see [`crate::theme_registry`].

pub use fs_kernel_catalogs::themes::ThemeRef;

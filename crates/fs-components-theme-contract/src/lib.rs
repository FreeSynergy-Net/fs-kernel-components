//! The theme contract: a theme (style, icon set, font, motion, sound) is found by name; a registry lists names and loads one.
//!
//! Pattern: Repository + Registry - the readers of folders are adapters behind [`ThemeRegistry`]. The contract holds only the trait
//! and the value types, no private registry service. It lives in the components repository because components is its only user; when
//! a second repository needs it (an installer or catalog reading theme packages or the stack), it moves ONCE to the owner of the
//! appearance resource kind. Taken over from `fs-kernel-catalogs` (module `themes`), which no longer has it.
//!
//! Deliberately NOT here: reading CSS, the style stack, any folder or file access, any window crate.

mod kind;
mod layered;
mod memory;
mod name;
mod reference;
mod registry;

pub use kind::{Resolution, ThemeKind};
pub use layered::Layered;
pub use memory::MemoryRegistry;
pub use name::{ThemeName, is_valid_name};
pub use reference::{Origin, ThemeRef};
pub use registry::{ThemeError, ThemeFile, ThemeRegistry};

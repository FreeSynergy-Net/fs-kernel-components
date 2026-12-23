//! `fs-components-themes`: the themes of FreeSynergy that need Blinc's CSS parser (ADR 0066).
//!
//! It reads theme files (`theme.css`, stacks, notes of a stack), holds the Admin style (whose rules are a CSS file) and the style in
//! use. The plain-data side (`Style`, tokens, icons, registries, the four table styles) is `fs-components-styles`, which has no Blinc,
//! so `fs-components-form` stays neutral.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::unreadable_literal,
    clippy::too_many_lines,
    clippy::cast_possible_truncation
)]

mod chosen;
mod current;
mod lookup;
pub mod theme_builtin;
pub mod theme_css;
mod theme_defaults;
pub mod theme_note;
pub mod theme_stack;
pub mod theme_tokens;
mod theme_values;

pub use chosen::{ChosenStyle, Found, StyleName};
pub use current::{current_look, current_style, set_current_look, set_current_style};
pub use lookup::{Builtin, style};
pub use theme_builtin::builtin_registry;
pub use theme_css::{CssThemeError, read_from, read_style, style_of, unknown_tokens};
pub use theme_note::{Below, StackNote};
pub use theme_stack::{DEFAULT_BOTTOM, Stacked, ThemeStack, read_stack};

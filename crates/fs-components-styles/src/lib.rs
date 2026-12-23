//! `fs-components-styles`: the style system of FreeSynergy (ADR 0066, items 5 and 6).
//!
//! A [`Style`] is plain data: spacing, heights, type, radii, colours (light and dark), effects (glass,
//! backdrop, shadow, focus ring) and an icon set. Four are built in: Admin (SAP Fiori measures),
//! Simple, Apple, Windows. No Blinc here, no CSS reader (`fs-components-themes` reads theme files and answers for Admin): views in `fs-components-fields` and others read a style
//! and turn it into elements. [`Style::demands`] lists what a style asks of the GUI engine, so each
//! request can be measured.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// A style is one long table of numbers (`styles/*.rs`), not logic: it may exceed 100 lines.
// Colours are written as hex `0xRRGGBB`, the notation of every design sheet; the casts in `Rgba::hex` take one byte each on purpose.
#![allow(
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::unreadable_literal,
    clippy::too_many_lines,
    clippy::cast_possible_truncation
)]

mod builtin_drawings;
pub mod builtin_icons;
mod builtin_style;
pub mod color;
pub mod content_colour;
pub mod effects;
pub mod icon_context;
pub mod icon_lookup;
pub mod icon_name;
pub mod icon_names;
mod icons;
#[cfg(feature = "conformance")]
pub mod icons_kit;
pub mod style;
pub mod styles;
pub mod swatch_palette;
pub mod theme_dir;
pub mod theme_kind;
pub mod theme_ref;
pub mod theme_registry;
pub mod tokens;

pub use builtin_style::add_style_texts;
pub use color::Rgba;
pub use content_colour::ContentLook;
pub use effects::{Effects, FocusRing, Shadow, Surface};
pub use icon_context::IconContext;
pub use icon_lookup::{FoundIcon, IconLookup, IconPicture, IconSize, Icons, MissingIcon, Png, Svg};
pub use icon_name::{IconName, IconNameProblem};
pub use icons::{Cap, IconSet, Join};
pub use style::{Demand, Provenance, Style, StyleCatalog, StyleId, table_style};
pub use swatch_palette::SWATCH_PALETTE;
pub use theme_dir::{
    FolderRegistry, SYSTEM_DIR, default_registry, icon_base_dirs, registry_from, registry_of,
    user_dir,
};
pub use theme_registry::{
    Layered, MemoryRegistry, Origin, Resolution, ThemeError, ThemeFile, ThemeKind, ThemeRef,
    ThemeRegistry,
};
pub use tokens::{Heights, Palette, Radii, Spacing, Type};

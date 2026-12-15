//! Shared helpers of the registry tests: names are `ThemeName`s (parsed once), lists are compared as text.
//!
//! Pattern: none (tests).
#![allow(dead_code)]

use fs_components_styles::theme_registry::ThemeName;

/// A name the test knows is good.
pub fn n(text: &str) -> ThemeName {
    ThemeName::parse(text).expect("a good name")
}

/// The names as text, for comparing with a list.
pub fn words(names: &[ThemeName]) -> Vec<&str> {
    names.iter().map(ThemeName::as_str).collect()
}

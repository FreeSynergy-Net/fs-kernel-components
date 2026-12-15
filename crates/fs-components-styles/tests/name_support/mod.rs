//! Shared helpers of the registry tests: names are `StyleName`s (parsed once), lists are compared as text.
//!
//! Pattern: none (tests).
#![allow(dead_code)]

use fs_components_styles::theme_registry::StyleName;

/// A name the test knows is good.
pub fn n(text: &str) -> StyleName {
    StyleName::parse(text).expect("a good name")
}

/// The names as text, for comparing with a list.
pub fn words(names: &[StyleName]) -> Vec<&str> {
    names.iter().map(StyleName::as_str).collect()
}

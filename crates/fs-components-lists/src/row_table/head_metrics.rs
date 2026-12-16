//! The measures and glyphs of the head of a row-table.
//!
//! Pattern: Value Object with a data default – `data/columns.toml` (`[head]`), read once.

use std::sync::OnceLock;

/// Pattern: Value Object – height of the head, room of the edge that is dragged, step of the keys, the two arrows.
#[derive(Clone, Debug)]
pub struct HeadMetrics {
    /// Height of the head row in logical pixels.
    pub height: f32,
    /// Width of the edge that is dragged to resize.
    pub edge: f32,
    /// The step of a width key, in logical pixels.
    pub step: f32,
    /// The icon name of an ascending column (`view-sort-ascending`).
    pub icon_ascending: String,
    /// The icon name of a descending column (`view-sort-descending`).
    pub icon_descending: String,
    /// The size of the arrow icon in logical pixels.
    pub icon_px: f32,
}

impl HeadMetrics {
    /// The shipped data, read once.
    ///
    /// # Panics
    /// Never for the shipped file (a test reads it).
    #[must_use]
    pub fn standard() -> &'static Self {
        static ONCE: OnceLock<HeadMetrics> = OnceLock::new();
        ONCE.get_or_init(|| {
            let table: toml::Table = include_str!("../../data/columns.toml")
                .parse()
                .expect("data/columns.toml is valid");
            let head = &table["head"];
            let number = |name: &str| {
                let pixels = head[name].as_integer().and_then(|n| u16::try_from(n).ok());
                f32::from(pixels.unwrap_or_else(|| panic!("data/columns.toml: head.{name}")))
            };
            let word = |name: &str| {
                head[name]
                    .as_str()
                    .unwrap_or_else(|| panic!("data/columns.toml: head.{name}"))
                    .to_owned()
            };
            HeadMetrics {
                height: number("height"),
                edge: number("edge"),
                step: number("step"),
                icon_ascending: word("icon_ascending"),
                icon_descending: word("icon_descending"),
                icon_px: number("icon_px"),
            }
        })
    }
}

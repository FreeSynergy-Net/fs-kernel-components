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
    /// The arrow of an ascending column.
    pub arrow_ascending: String,
    /// The arrow of a descending column.
    pub arrow_descending: String,
}

impl HeadMetrics {
    /// The words shown when the layout of the person could not be read (a host text wins).
    ///
    /// # Panics
    /// Never for the shipped file (a test reads it).
    #[must_use]
    pub fn not_read_words() -> &'static str {
        static ONCE: OnceLock<String> = OnceLock::new();
        ONCE.get_or_init(|| {
            let table: toml::Table = include_str!("../../data/columns.toml")
                .parse()
                .expect("data/columns.toml is valid");
            table["texts"]["layout_not_read"]
                .as_str()
                .expect("data/columns.toml: texts.layout_not_read")
                .to_owned()
        })
    }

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
                arrow_ascending: word("arrow_ascending"),
                arrow_descending: word("arrow_descending"),
            }
        })
    }
}

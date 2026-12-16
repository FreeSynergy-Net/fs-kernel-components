//! The words of the form channels a canvas reads.
//!
//! Pattern: Value Object (from data) – the channel names of `data/channels.toml`, read once; the canvas names no field of a
//! module, a layout maps the module's fields to these channels.

use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{parse, word};

/// Pattern: Value Object – the channel names of the item rows and the frame-kind rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelWords {
    pub(crate) x: String,
    pub(crate) y: String,
    pub(crate) width: String,
    pub(crate) height: String,
    pub(crate) layer: String,
    pub(crate) links: String,
    pub(crate) from_anchors: String,
    pub(crate) to_anchors: String,
    pub(crate) bad_anchor: String,
    pub(crate) label: String,
    pub(crate) body: String,
    pub(crate) shape: String,
    pub(crate) rising: String,
    pub(crate) kind: String,
    pub(crate) rule: String,
    pub(crate) icon: String,
}

impl ChannelWords {
    /// The default, from `data/channels.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/channels.toml")).expect("data/channels.toml is valid")
    }

    /// The words from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming the word that is missing.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let get = |section: &str, key: &str| word(&table, section, key).map(str::to_owned);
        Ok(Self {
            x: get("item", "x")?,
            y: get("item", "y")?,
            width: get("item", "width")?,
            height: get("item", "height")?,
            layer: get("item", "layer")?,
            links: get("item", "links")?,
            from_anchors: get("item", "from_anchors")?,
            to_anchors: get("item", "to_anchors")?,
            bad_anchor: get("item", "bad_anchor")?,
            label: get("item", "label")?,
            body: get("item", "body")?,
            shape: get("item", "shape")?,
            rising: get("item", "rising")?,
            kind: get("kind", "word")?,
            rule: get("kind", "rule")?,
            icon: get("kind", "icon")?,
        })
    }
}

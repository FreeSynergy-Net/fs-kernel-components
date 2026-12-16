//! The name and icon of a frame tool, from data.
//!
//! Pattern: Value Object (a second constructor of `ToolIdentity`) – the name is the prefix of `data/tools.toml` and the kind
//! word; the icon NAME is the kind's entry of `[frame_icons]`, else the default of `[frame]`.

use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{bad, parse, word};
use fs_types::contract_name::CheckedName;

use super::ToolIdentity;
use crate::{FrameKind, IconName, ToolName};

impl ToolIdentity {
    /// The identity of the frame tool of `kind`, from the shipped data.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn frame(kind: &FrameKind) -> Self {
        Self::frame_from(include_str!("../../data/tools.toml"), kind)
            .expect("data/tools.toml is valid")
    }

    /// The identity of the frame tool of `kind` from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong.
    pub fn frame_from(text: &str, kind: &FrameKind) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let prefix = word(&table, "frame", "name_prefix")?;
        let icon = table
            .get("frame_icons")
            .and_then(|icons| icons.get(kind.as_str()))
            .and_then(toml::Value::as_str)
            .map_or_else(|| word(&table, "frame", "icon"), Ok)?;
        Ok(Self::of(
            ToolName::parse(&format!("{prefix}{kind}"))
                .map_err(|e| bad(&format!("frame.name_prefix: {e:?}")))?,
            IconName::parse(icon).map_err(|e| bad(&format!("frame icon: {e:?}")))?,
        ))
    }
}

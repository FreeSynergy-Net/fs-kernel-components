//! The name and icon of a frame tool, from data.
//!
//! Pattern: Value Object (a second constructor of `ToolIdentity`) – the name is the prefix of `data/tools.toml` and the kind
//! word; the icon NAME is the one the OWNER declares for the kind, else the default of `[frame]` (the canvas holds no list of
//! kinds or their icons).

use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{bad, parse, word};
use fs_kernel_types::contract_name::CheckedName;

use super::ToolIdentity;
use crate::{FrameKindDecl, IconName, ToolName};

impl ToolIdentity {
    /// The identity of the frame tool of the declared kind, from the shipped data.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn frame(decl: &FrameKindDecl) -> Self {
        Self::frame_from(include_str!("../../data/tools.toml"), decl)
            .expect("data/tools.toml is valid")
    }

    /// The identity of the frame tool of the declared kind from the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong.
    pub fn frame_from(text: &str, decl: &FrameKindDecl) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let prefix = word(&table, "frame", "name_prefix")?;
        let icon = match decl.icon() {
            Some(icon) => icon.clone(),
            None => IconName::parse(word(&table, "frame", "icon")?)
                .map_err(|e| bad(&format!("frame icon: {e:?}")))?,
        };
        Ok(Self::of(
            ToolName::parse(&format!("{prefix}{}", decl.kind()))
                .map_err(|e| bad(&format!("frame.name_prefix: {e:?}")))?,
            icon,
        ))
    }
}

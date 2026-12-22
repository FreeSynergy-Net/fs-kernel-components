//! The name and icon of a tool, from data.
//!
//! Pattern: Value Object – what a tool is called and which icon NAME it has (freedesktop; looked up in fs-icons, never drawn
//! here). Both stand in `data/tools.toml`.

use fs_components_form::view2d::ViewProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::{IconName, ToolName};
use fs_components_form::view2d::table::{bad, parse, word};

/// Pattern: Value Object – name and icon of a tool.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolIdentity {
    name: ToolName,
    icon: IconName,
}

impl ToolIdentity {
    /// The identity in `section` of `data/tools.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard(section: &str) -> Self {
        Self::parse(include_str!("../../data/tools.toml"), section)
            .expect("data/tools.toml is valid")
    }

    /// The identity in `section` of the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or wrong.
    pub fn parse(text: &str, section: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        Ok(Self {
            name: ToolName::parse(word(&table, section, "name")?)
                .map_err(|e| bad(&format!("{section}.name: {e:?}")))?,
            icon: IconName::parse(word(&table, section, "icon")?)
                .map_err(|e| bad(&format!("{section}.icon: {e:?}")))?,
        })
    }

    /// An identity of a name and an icon name.
    pub(super) fn of(name: ToolName, icon: IconName) -> Self {
        Self { name, icon }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &ToolName {
        &self.name
    }

    /// The icon name.
    #[must_use]
    pub fn icon(&self) -> &IconName {
        &self.icon
    }
}

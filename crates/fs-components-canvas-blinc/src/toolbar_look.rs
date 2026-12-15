//! The icons of the toolbar besides the tools, from data.
//!
//! Pattern: Value Object – freedesktop icon NAMES (`data/toolbar.toml`); the icon set draws them, never this crate.

use fs_components_canvas::IconName;
use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{bad, parse, word};
use fs_types::contract_name::CheckedName;

/// Pattern: Value Object – the icon names of the zoom buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolbarIcons {
    zoom_in: IconName,
    zoom_out: IconName,
    fit: IconName,
}

impl ToolbarIcons {
    /// The default, from `data/toolbar.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/toolbar.toml")).expect("data/toolbar.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing or not an icon name.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let icon = |section: &str| {
            IconName::parse(word(&table, section, "icon")?)
                .map_err(|e| bad(&format!("{section}.icon: {e:?}")))
        };
        Ok(Self {
            zoom_in: icon("zoom_in")?,
            zoom_out: icon("zoom_out")?,
            fit: icon("fit")?,
        })
    }

    /// The icon of the zoom in button.
    pub(crate) fn zoom_in(&self) -> &IconName {
        &self.zoom_in
    }

    /// The icon of the zoom out button.
    pub(crate) fn zoom_out(&self) -> &IconName {
        &self.zoom_out
    }

    /// The icon of the fit button.
    pub(crate) fn fit(&self) -> &IconName {
        &self.fit
    }
}

#[cfg(test)]
mod tests {
    use fs_types::contract_name::CheckedName;

    use super::ToolbarIcons;

    #[test]
    fn the_shipped_file_names_three_icons() {
        let icons = ToolbarIcons::standard();
        assert_eq!(icons.zoom_in().as_str(), "zoom-in");
        assert_eq!(icons.zoom_out().as_str(), "zoom-out");
        assert_eq!(icons.fit().as_str(), "zoom-fit-best");
    }

    #[test]
    fn a_name_that_is_not_a_word_is_refused() {
        let text = include_str!("../data/toolbar.toml").replace("zoom-in", "Not A Word");
        assert!(ToolbarIcons::parse(&text).is_err());
    }
}

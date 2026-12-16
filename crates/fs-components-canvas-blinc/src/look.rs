//! The strokes of a canvas, from data.
//!
//! Pattern: Value Object – the line widths and shares no style says; the default ships as data (`data/draw.toml`), a program
//! may hand another set. Colours, fonts and gaps are the style's (`Look`), not here.

use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{bad, number, parse};

/// Pattern: Value Object – how thick and how strong things are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLook {
    link: f32,
    link_selected: f32,
    head: f32,
    head_half: f32,
    border: f32,
    border_selected: f32,
    handle: f32,
    ghost: f32,
    band: f32,
    ghost_width: f32,
    grid_width: f32,
    grid_opacity: f32,
    anchor: f32,
    anchor_active: f32,
}

/// A number of the file as the `f32` of the toolkit.
#[allow(clippy::cast_possible_truncation)]
fn small(value: f64) -> f32 {
    value as f32
}

impl DrawLook {
    /// The default, from `data/draw.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/draw.toml")).expect("data/draw.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` naming what is missing, not a number, or a share outside 0..1.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let get = |section: &str, key: &str| number(&table, section, key).map(small);
        let share = |section: &str, key: &str| {
            get(section, key).and_then(|v| {
                if (0.0..=1.0).contains(&v) {
                    Ok(v)
                } else {
                    Err(bad(&format!("{section}.{key} must be between 0 and 1")))
                }
            })
        };
        Ok(Self {
            link: get("link", "width")?,
            link_selected: get("link", "selected")?,
            head: get("link", "head")?,
            head_half: get("link", "head_half")?,
            border: get("card", "border")?,
            border_selected: get("card", "selected")?,
            handle: get("card", "handle")?,
            ghost: share("ghost", "opacity")?,
            band: share("ghost", "band")?,
            ghost_width: get("ghost", "width")?,
            grid_width: get("backdrop", "width")?,
            grid_opacity: share("backdrop", "opacity")?,
            anchor: get("anchor", "handle")?,
            anchor_active: get("anchor", "active")?,
        })
    }

    /// Width of a connector, of a selected one.
    pub(crate) fn link(&self, selected: bool) -> f32 {
        if selected {
            self.link_selected
        } else {
            self.link
        }
    }

    /// Length and half width of the arrow head.
    pub(crate) fn head(&self) -> (f32, f32) {
        (self.head, self.head_half)
    }

    /// Border of an item, of a selected one.
    pub(crate) fn border(&self, selected: bool) -> f32 {
        if selected {
            self.border_selected
        } else {
            self.border
        }
    }

    /// Side of the resize handle.
    pub(crate) fn handle(&self) -> f32 {
        self.handle
    }

    /// Strength of the shadow of a dragged item.
    pub(crate) fn ghost(&self) -> f32 {
        self.ghost
    }

    /// Strength of the rubber band.
    pub(crate) fn band(&self) -> f32 {
        self.band
    }

    /// Width of the line of a shadow, a band and a connector being drawn.
    pub(crate) fn ghost_width(&self) -> f32 {
        self.ghost_width
    }

    /// Side of an anchor handle, and of the one a drop would use.
    pub(crate) fn anchor(&self) -> (f32, f32) {
        (self.anchor, self.anchor_active)
    }

    /// Width and strength of the grid.
    pub(crate) fn grid(&self) -> (f32, f32) {
        (self.grid_width, self.grid_opacity)
    }
}

#[cfg(test)]
mod tests {
    use super::DrawLook;

    #[test]
    fn the_shipped_file_is_valid() {
        let look = DrawLook::standard();
        assert!(look.link(true) > look.link(false));
        assert!(look.band() > 0.0 && look.band() <= 1.0);
    }

    #[test]
    fn a_share_above_one_is_refused() {
        let text = include_str!("../data/draw.toml").replace("band = 0.15", "band = 1.5");
        assert!(DrawLook::parse(&text).is_err());
    }

    #[test]
    fn a_missing_key_is_refused() {
        let text = include_str!("../data/draw.toml").replace("head_half = 5.0", "");
        assert!(DrawLook::parse(&text).is_err());
    }
}

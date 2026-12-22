//! The icon set: our own glyphs on a 24 x 24 grid, drawn with the line parameters of a style.
//!
//! Pattern: Value object (`IconSet` holds how to draw) over the built-in outlines (`builtin_icons`). The shapes are
//! drawn by us for this project; none is taken from another icon set (ADR 0066, item 6). What a
//! style changes is the line: width, ends, corners and the default size. A style with entirely
//! different shapes would add a second path table; that is not built (Unsupported).
//!
//! Deprecated path: icons come from a set outside the code. Until that set has these names, [`IconSet`] answers the port
//! [`Icons`] with the drawings it has (Adapter), so a caller asks by name already today.

use crate::builtin_icons;
use crate::color::Rgba;
use crate::icon_lookup::{FoundIcon, IconLookup, IconPicture, IconSize, Icons, MissingIcon, Svg};
use crate::icon_name::IconName;
#[cfg(test)]
use crate::icon_names;

/// How the end of a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    /// Cut off flat at the end point.
    Butt,
    /// Half circle.
    Round,
    /// Flat, half a line width beyond.
    Square,
}

/// How two lines meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// Sharp point.
    Miter,
    /// Rounded.
    Round,
}

/// How a style draws the glyphs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconSet {
    /// Line width on the 24 grid.
    pub stroke: f32,
    /// Line ends.
    pub cap: Cap,
    /// Line corners.
    pub join: Join,
    /// Size in pixels when the caller does not say.
    pub size: f32,
}

impl IconSet {
    /// A complete SVG document of the built-in icon `name` (the unknown file when none is built in) in `color`, `size` pixels wide (None = the set's size).
    pub fn svg(&self, name: IconName, color: Rgba, size: Option<f32>) -> String {
        self.document(
            builtin_icons::drawing(name),
            &color.css(),
            size.unwrap_or(self.size),
        )
    }

    /// The document of `name` with the line of this set, `stroke` being a CSS colour value.
    fn document(&self, outline: &str, stroke: &str, size: f32) -> String {
        let cap = match self.cap {
            Cap::Butt => "butt",
            Cap::Round => "round",
            Cap::Square => "square",
        };
        let join = match self.join {
            Join::Miter => "miter",
            Join::Round => "round",
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 24 24\"><path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\"/></svg>",
            outline, stroke, self.stroke
        )
    }
}

/// Pattern: Adapter — our drawn glyphs behind the port [`Icons`], in the line of the style and the colour of the text.
impl Icons for IconSet {
    // An icon size is a few hundred pixels at most; `f32` holds it exactly.
    #[allow(clippy::cast_precision_loss)]
    fn icon(&self, name: IconName, size: IconSize) -> IconLookup {
        std::iter::successors(Some(name), |wider| wider.shorter())
            .find_map(|candidate| {
                let outline = builtin_icons::outline(candidate)?;
                let picture = Svg::new(&self.document(outline, "currentColor", size.get() as f32))?;
                Some(FoundIcon::new(
                    name,
                    candidate,
                    IconPicture::Vector(picture),
                ))
            })
            .map_or_else(
                || IconLookup::Missing(MissingIcon::new(name)),
                IconLookup::Found,
            )
    }
}

impl IconSet {
    /// A complete SVG document of only the sign of a file icon (what is drawn on the sheet), in `colour`: the sheet
    /// itself is drawn by the caller, so that it can have its own ground, edge and shadow.
    pub fn svg_sign(&self, name: IconName, colour: Rgba, size: Option<f32>) -> String {
        let size = size.unwrap_or(self.size);
        let cap = match self.cap {
            Cap::Butt => "butt",
            Cap::Round => "round",
            Cap::Square => "square",
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 24 24\"><path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"round\"/></svg>",
            builtin_icons::sign(name),
            colour.css(),
            self.stroke * 0.9
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_icon_has_a_sign_and_the_others_have_none() {
        let set = IconSet {
            stroke: 1.5,
            cap: Cap::Round,
            join: Join::Round,
            size: 20.0,
        };
        let sign = set.svg_sign(icon_names::APPLICATION_PDF, Rgba::hex(0xD04437), None);
        assert!(
            sign.contains("#d04437")
                && sign.contains(builtin_icons::sign(icon_names::APPLICATION_PDF))
        );
        assert!(
            !sign.contains("M6 3h8l4 4"),
            "the sheet is not part of the sign"
        );
    }

    #[test]
    fn svg_carries_the_line_parameters() {
        let set = IconSet {
            stroke: 1.5,
            cap: Cap::Round,
            join: Join::Miter,
            size: 20.0,
        };
        let svg = set.svg(icon_names::MAIL_MESSAGE_NEW, Rgba::hex(0x112233), None);
        assert!(svg.contains("stroke-width=\"1.5\""));
        assert!(svg.contains("stroke-linecap=\"round\""));
        assert!(svg.contains("stroke-linejoin=\"miter\""));
        assert!(svg.contains("width=\"20\""));
        assert!(svg.contains("#112233"));
    }
}

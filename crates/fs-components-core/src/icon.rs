//! `icon`: one glyph of our own icon set (`fs-components-styles`) as an element, in a tone of the theme.
//!
//! Pattern: Adapter — the shapes are data in `fs-components-styles` (drawn by us, ADR 0066, no other icon set);
//! this is the one place that turns a glyph into a Blinc element, so every widget and workbench draws icons alike.
//! A file kind has its own colour, so a folder or a picture is known at a glance; the rest follows the theme.

use blinc_layout::div::div;
use blinc_layout::svg::svg;
use blinc_theme::{ColorToken, ThemeState};
use fs_components_styles::Rgba;
use fs_components_styles::styles::colour_roles::{self, IconKind};
use fs_components_themes::{current_style, style};

pub use fs_components_styles::{IconName, icon_names};

use crate::Element;

/// The least WCAG 2.x contrast of the outline of an icon against the row it stands on: 3.0, the value WCAG 2.1 (1.4.11,
/// non-text contrast) asks of the parts of a control that must be seen. Not in `TOKENS.md` (that file holds spaces,
/// sizes, radii and colour roles, no threshold), so it is named here, once.
pub const MIN_ICON_CONTRAST: f32 = 3.0;

/// How an icon is coloured.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The colour of text.
    Normal,
    /// The colour of secondary text.
    Muted,
    /// The accent of the theme.
    Accent,
    /// The colour that belongs to the kind of file the glyph shows (a folder is amber, a picture green, ...).
    Kind,
}

fn rgba(c: blinc_core::Color) -> Rgba {
    // Truncation is what is meant: a colour channel is 0.0..=1.0 here.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgba {
        r: byte(c.r),
        g: byte(c.g),
        b: byte(c.b),
        a: byte(c.a),
    }
}

/// The kind of file a glyph shows, if it shows one.
fn kind_of(glyph: IconName) -> Option<IconKind> {
    Some(match glyph {
        icon_names::FOLDER => IconKind::Folder,
        icon_names::IMAGE_X_GENERIC => IconKind::Image,
        icon_names::TEXT_X_GENERIC => IconKind::Text,
        icon_names::PACKAGE_X_GENERIC => IconKind::Archive,
        icon_names::AUDIO_X_GENERIC => IconKind::Audio,
        icon_names::VIDEO_X_GENERIC => IconKind::Video,
        icon_names::APPLICATION_PDF => IconKind::Pdf,
        icon_names::X_OFFICE_SPREADSHEET => IconKind::Sheet,
        icon_names::X_OFFICE_DOCUMENT => IconKind::Doc,
        icon_names::X_OFFICE_PRESENTATION => IconKind::Slides,
        icon_names::TEXT_X_SCRIPT => IconKind::Code,
        icon_names::FREESYNERGY_FILE_UNKNOWN => IconKind::Unknown,
        _ => return None,
    })
}

/// The colour of the kind of file a glyph shows, in the style in use ([`fs_components_themes::current_style`]); other glyphs
/// have none and read as text. The colours are tokens of the style (`styles::colour_roles`), so a change of style changes them.
pub fn kind_colour(glyph: IconName) -> Option<Rgba> {
    kind_of(glyph).map(|kind| colour_roles::kind_colour(current_style(), kind))
}

/// The colour of a tone (`glyph`: the kind it shows, if the tone is `Kind`).
pub fn tone_colour(tone: Tone, glyph: Option<IconName>) -> blinc_core::Color {
    let theme = ThemeState::get();
    match tone {
        Tone::Kind => glyph.and_then(kind_colour).map_or_else(
            || theme.color(ColorToken::TextPrimary),
            |c| {
                blinc_core::Color::rgba(
                    f32::from(c.r) / 255.0,
                    f32::from(c.g) / 255.0,
                    f32::from(c.b) / 255.0,
                    f32::from(c.a) / 255.0,
                )
            },
        ),
        Tone::Normal => theme.color(ColorToken::TextPrimary),
        Tone::Muted => theme.color(ColorToken::TextSecondary),
        Tone::Accent => theme.color(ColorToken::Primary),
    }
}

/// The icon `glyph`, `px` pixels square, in `tone`.
pub fn icon(glyph: IconName, px: f32, tone: Tone) -> impl Element + use<> {
    icon_stroked(glyph, px, tone, None)
}

/// Like [`icon`] with a line at least `least` device pixels wide (`None`: the style's own line). A thin line of a small
/// symbol (the style's 1.2 on a 24 grid is 0.7 px at 14 px) is smeared over two pixels and never reaches
/// [`MIN_ICON_CONTRAST`] against its ground, light on dark least of all (the arrow of the selected row under Craft).
pub fn icon_stroked(
    glyph: IconName,
    px: f32,
    tone: Tone,
    least: Option<f32>,
) -> impl Element + use<> {
    let theme = ThemeState::get();
    let colour = match tone {
        Tone::Kind => {
            kind_colour(glyph).unwrap_or_else(|| rgba(theme.color(ColorToken::TextPrimary)))
        }
        Tone::Normal => rgba(theme.color(ColorToken::TextPrimary)),
        Tone::Muted => rgba(theme.color(ColorToken::TextSecondary)),
        Tone::Accent => rgba(theme.color(ColorToken::Primary)),
    };
    let mut set = style(current_style()).icons;
    if let Some(least) = least {
        set.stroke = set.stroke.max(least * 24.0 / px);
    }
    if tone == Tone::Kind
        && let Some(kind) = super::icon_kind::kind_icon(glyph, px)
    {
        return div().flex_shrink_0().child(kind);
    }
    div().flex_shrink_0().child(
        svg(set.svg(glyph, colour, Some(px)))
            .size(px, px)
            .color(blinc_core::Color::rgba(
                f32::from(colour.r) / 255.0,
                f32::from(colour.g) / 255.0,
                f32::from(colour.b) / 255.0,
                f32::from(colour.a) / 255.0,
            ))
            .stroke_width(set.stroke),
    )
}

/// The glyph of a media type: what a folder or a file of this kind looks like. `None` = a folder is asked with
/// `folder`; an unknown type is [`icon_names::FREESYNERGY_FILE_UNKNOWN`].
pub fn glyph_of(media_type: &str, folder: bool) -> IconName {
    if folder {
        return icon_names::FOLDER;
    }
    let (major, sub) = media_type.split_once('/').unwrap_or((media_type, ""));
    match major {
        "image" => icon_names::IMAGE_X_GENERIC,
        "audio" => icon_names::AUDIO_X_GENERIC,
        "video" => icon_names::VIDEO_X_GENERIC,
        "text" => match sub {
            "csv" | "tab-separated-values" => icon_names::X_OFFICE_SPREADSHEET,
            "html" | "css" | "javascript" => icon_names::TEXT_X_SCRIPT,
            s if s.starts_with("x-") => icon_names::TEXT_X_SCRIPT,
            _ => icon_names::TEXT_X_GENERIC,
        },
        "application" => match sub {
            "pdf" => icon_names::APPLICATION_PDF,
            "zip" | "gzip" | "x-tar" | "x-7z-compressed" | "x-rar-compressed" => {
                icon_names::PACKAGE_X_GENERIC
            }
            "json" | "xml" | "yaml" | "toml" | "sql" | "javascript" => icon_names::TEXT_X_SCRIPT,
            s if s.contains("spreadsheet") || s.contains("excel") => {
                icon_names::X_OFFICE_SPREADSHEET
            }
            s if s.contains("presentation") || s.contains("powerpoint") => {
                icon_names::X_OFFICE_PRESENTATION
            }
            s if s.contains("wordprocessing")
                || s.contains("opendocument.text")
                || s.contains("msword") =>
            {
                icon_names::X_OFFICE_DOCUMENT
            }
            _ => icon_names::FREESYNERGY_FILE_UNKNOWN,
        },
        _ => icon_names::FREESYNERGY_FILE_UNKNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::{glyph_of, icon_names, kind_colour};

    #[test]
    fn a_media_type_has_the_glyph_of_its_kind() {
        assert_eq!(glyph_of("image/jpeg", false), icon_names::IMAGE_X_GENERIC);
        assert_eq!(
            glyph_of("application/pdf", false),
            icon_names::APPLICATION_PDF
        );
        assert_eq!(
            glyph_of("application/zip", false),
            icon_names::PACKAGE_X_GENERIC
        );
        assert_eq!(glyph_of("text/markdown", false), icon_names::TEXT_X_GENERIC);
        assert_eq!(glyph_of("text/x-rust", false), icon_names::TEXT_X_SCRIPT);
        assert_eq!(
            glyph_of("text/csv", false),
            icon_names::X_OFFICE_SPREADSHEET
        );
        assert_eq!(
            glyph_of(
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                false
            ),
            icon_names::X_OFFICE_SPREADSHEET
        );
        assert_eq!(
            glyph_of("application/octet-stream", false),
            icon_names::FREESYNERGY_FILE_UNKNOWN
        );
        assert_eq!(glyph_of("", true), icon_names::FOLDER);
    }

    #[test]
    fn file_kinds_have_a_colour_and_actions_follow_the_theme() {
        assert!(kind_colour(icon_names::FOLDER).is_some());
        assert!(kind_colour(icon_names::USER_TRASH).is_none());
    }
}

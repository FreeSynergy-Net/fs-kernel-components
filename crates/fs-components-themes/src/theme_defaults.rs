//! The default font and icon line of a theme without a base, read from `data/theme-defaults.toml`.
//!
//! Pattern: Value Object (named data read once); the shipped file is the default, the constants below are only the last resort
//! when the shipped file itself cannot be read (a test proves it can).

use std::sync::OnceLock;

use fs_components_styles::{Cap, IconSet, Join};

const DATA: &str = include_str!("../data/theme-defaults.toml");

/// What a theme without a base gets.
pub(crate) struct ThemeDefaults {
    pub(crate) fonts: &'static [&'static str],
    pub(crate) icons: IconSet,
}

impl ThemeDefaults {
    /// The shipped data, read once.
    pub(crate) fn shipped() -> &'static Self {
        static SHIPPED: OnceLock<ThemeDefaults> = OnceLock::new();
        SHIPPED.get_or_init(|| Self::parse(DATA).unwrap_or_else(Self::last_resort))
    }

    fn last_resort() -> Self {
        Self {
            fonts: &["sans-serif"],
            icons: IconSet {
                stroke: 1.5,
                cap: Cap::Round,
                join: Join::Round,
                size: 24.0,
            },
        }
    }

    /// `None` when a row is missing or unknown: the whole file is refused, never half read.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let doc = text.parse::<toml::Table>().ok()?;
        let fonts: Vec<&'static str> = doc
            .get("fonts")?
            .as_array()?
            .iter()
            .map(|f| {
                f.as_str()
                    .map(|s| &*Box::leak(s.to_owned().into_boxed_str()))
            })
            .collect::<Option<_>>()?;
        let icons = doc.get("icons")?.as_table()?;
        #[allow(clippy::cast_possible_truncation)]
        let number = |key: &str| icons.get(key)?.as_float().map(|n| n as f32);
        let cap = match icons.get("cap")?.as_str()? {
            "butt" => Cap::Butt,
            "round" => Cap::Round,
            "square" => Cap::Square,
            _ => return None,
        };
        let join = match icons.get("join")?.as_str()? {
            "miter" => Join::Miter,
            "round" => Join::Round,
            _ => return None,
        };
        Some(Self {
            fonts: Box::leak(fonts.into_boxed_slice()),
            icons: IconSet {
                stroke: number("stroke")?,
                cap,
                join,
                size: number("size")?,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_reads_and_says_what_the_styles_always_had() {
        let d = ThemeDefaults::parse(DATA).expect("the shipped data reads");
        assert_eq!(d.fonts, ["Inter", "Noto Sans", "DejaVu Sans"]);
        assert_eq!(d.icons.cap, Cap::Butt);
        assert_eq!(d.icons.join, Join::Miter);
        assert!(
            (d.icons.stroke - 1.2).abs() < f32::EPSILON
                && (d.icons.size - 20.0).abs() < f32::EPSILON
        );
    }

    #[test]
    fn a_word_nobody_knows_refuses_the_file() {
        assert!(ThemeDefaults::parse(&DATA.replace("butt", "pointy")).is_none());
        assert!(ThemeDefaults::parse("fonts = []").is_none());
    }
}

//! Where the number format of a language comes from.
//!
//! Pattern: Strategy – [`NumberFormatSource`] answers the format of a locale; [`BundledNumberFormats`] reads the data file
//! `data.toml` shipped in this crate (the part of the language profile for numbers). A host with a fuller profile store brings its
//! own source.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use fs_components_words::Locale;

use super::format::NumberFormat;

/// Something that knows how a language writes numbers.
pub trait NumberFormatSource: Send + Sync {
    /// The format of `locale`; a language the source does not know reads like English.
    fn format(&self, locale: &Locale) -> NumberFormat;
}

const DATA: &str = include_str!("data.toml");

/// The formats shipped with this crate (`data.toml`).
#[derive(Debug, Clone, Copy, Default)]
pub struct BundledNumberFormats;

fn table() -> &'static BTreeMap<String, NumberFormat> {
    static TABLE: OnceLock<BTreeMap<String, NumberFormat>> = OnceLock::new();
    TABLE.get_or_init(|| read(DATA))
}

/// The tables of a data text; an entry without a one-character decimal separator is skipped (a test guards the shipped file).
fn read(data: &str) -> BTreeMap<String, NumberFormat> {
    let Ok(root) = data.parse::<toml::Table>() else {
        return BTreeMap::new();
    };
    let one = |t: &toml::Table, key: &str| {
        let mut chars = t.get(key)?.as_str()?.chars();
        let c = chars.next()?;
        chars.next().is_none().then_some(c)
    };
    root.iter()
        .filter_map(|(lang, v)| {
            let t = v.as_table()?;
            Some((
                lang.clone(),
                NumberFormat::new(one(t, "decimal")?, one(t, "grouping")),
            ))
        })
        .collect()
}

impl NumberFormatSource for BundledNumberFormats {
    fn format(&self, locale: &Locale) -> NumberFormat {
        let table = table();
        locale
            .chain()
            .iter()
            .chain([&Locale::english()])
            .find_map(|l| table.get(l.primary()).copied())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(tag: &str) -> NumberFormat {
        BundledNumberFormats.format(&Locale::parse(tag).unwrap())
    }

    #[test]
    fn the_shipped_data_reads_and_gives_each_language_its_separator() {
        assert_eq!(read(DATA).len(), 3, "every table of data.toml is read");
        assert_eq!(of("en").decimal_separator(), '.');
        assert_eq!(of("de").decimal_separator(), ',');
        assert_eq!(of("de-AT").decimal_separator(), ',');
        assert_eq!(of("de").grouping_separator(), Some('.'));
        assert_eq!(
            of("xx").decimal_separator(),
            '.',
            "unknown reads like English"
        );
    }
}

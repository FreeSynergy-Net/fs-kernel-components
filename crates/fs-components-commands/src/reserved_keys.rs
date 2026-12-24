//! [`ReservedKeys`]: the keys a program description may not bind, as data with a floor in code.
//!
//! Pattern: Specification (is this shortcut reserved on this platform?) over a Registry of entries read from data. The
//! shipped file `data/reserved-keys.toml` is the changeable default (§7a.10); [`FLOOR`] is the security floor no file
//! may lower: a file may add reserved keys, never take one away ("stricter yes, weaker never").

use std::fmt;

use crate::display::Platform;
use crate::shortcut::{Shortcut, ShortcutError};

/// The keys that are reserved everywhere, whatever the data says (owner wins; c0, 18.11.).
pub const FLOOR: [&str; 8] = [
    "Tab",
    "Shift+Tab",
    "F1",
    "F6",
    "Shift+F6",
    "F10",
    "Escape",
    "Primary+Q",
];

/// The ONE meaning of each key of the [`FLOOR`] (the window's own keys): a key map may bind such a key to this word only. Same order
/// as [`FLOOR`]; the words are those of the key map vocabulary where it has one.
const FLOOR_WORDS: [&str; 8] = [
    "focus-next",
    "focus-previous",
    "help",
    "pane-next",
    "pane-previous",
    "menu-bar",
    "cancel",
    "quit",
];

/// The data shipped with the crate: the default list, read by [`ReservedKeys::standard`].
const SHIPPED: &str = include_str!("../data/reserved-keys.toml");

/// Why a reserved-keys file is refused.
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum ReservedKeysError {
    /// Not TOML, or not the shape of the file.
    Shape(String),
    /// A key that is no shortcut.
    Key(String, ShortcutError),
    /// A `platform` that is not `linux`, `windows` or `mac`.
    Platform(String),
    /// A key of the floor is missing: a file may add, never remove.
    FloorLowered(String),
}

impl fmt::Display for ReservedKeysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(why) => write!(f, "reserved keys: {why}"),
            Self::Key(key, why) => write!(f, "reserved keys: {key:?}: {why}"),
            Self::Platform(name) => write!(f, "reserved keys: unknown platform {name:?}"),
            Self::FloorLowered(key) => write!(f, "reserved keys: the floor key {key:?} is missing"),
        }
    }
}

impl std::error::Error for ReservedKeysError {}

/// One reserved key, everywhere or on one platform.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    shortcut: Shortcut,
    platform: Option<Platform>,
}

/// The reserved keys of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReservedKeys {
    entries: Vec<Entry>,
}

impl ReservedKeys {
    /// The floor alone: what no data can lower.
    #[must_use]
    pub fn floor() -> Self {
        Self {
            entries: FLOOR
                .iter()
                .filter_map(|t| Shortcut::parse(t).ok())
                .map(|shortcut| Entry {
                    shortcut,
                    platform: None,
                })
                .collect(),
        }
    }

    /// The shipped default list. Should the shipped file ever be unreadable, the floor stands (the safe side).
    #[must_use]
    pub fn standard() -> Self {
        Self::from_toml(SHIPPED).unwrap_or_else(|_| Self::floor())
    }

    /// Read a list from TOML text: `[[reserved]]` tables with `key` and an optional `platform`.
    ///
    /// # Errors
    /// [`ReservedKeysError`] for a text that is not the shape, a key that is no shortcut, an unknown platform, or a file
    /// that lacks a key of the [`FLOOR`].
    pub fn from_toml(text: &str) -> Result<Self, ReservedKeysError> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| ReservedKeysError::Shape(e.message().to_owned()))?;
        let rows = match table.get("reserved") {
            None => &[][..],
            Some(toml::Value::Array(rows)) => rows.as_slice(),
            Some(_) => return Err(ReservedKeysError::Shape("`reserved` is not a list".into())),
        };
        let mut entries = Vec::with_capacity(rows.len());
        for row in rows {
            let key = row
                .get("key")
                .and_then(toml::Value::as_str)
                .ok_or_else(|| ReservedKeysError::Shape("a row without `key`".into()))?;
            let shortcut =
                Shortcut::parse(key).map_err(|e| ReservedKeysError::Key(key.to_owned(), e))?;
            let platform = match row.get("platform").and_then(toml::Value::as_str) {
                None => None,
                Some("linux") => Some(Platform::Linux),
                Some("windows") => Some(Platform::Windows),
                Some("mac") => Some(Platform::Mac),
                Some(other) => return Err(ReservedKeysError::Platform(other.to_owned())),
            };
            entries.push(Entry { shortcut, platform });
        }
        let list = Self { entries };
        list.check_floor()?;
        Ok(list)
    }

    /// Every floor key must be reserved on every platform.
    fn check_floor(&self) -> Result<(), ReservedKeysError> {
        for text in FLOOR {
            let Ok(floor) = Shortcut::parse(text) else {
                continue;
            };
            let everywhere = [Platform::Linux, Platform::Windows, Platform::Mac]
                .into_iter()
                .all(|p| self.reserved(&floor, p));
            if !everywhere {
                return Err(ReservedKeysError::FloorLowered(text.to_owned()));
            }
        }
        Ok(())
    }

    /// Is `shortcut` reserved on `platform`? `Primary` is Ctrl on Linux and Windows and Cmd on the Mac, so
    /// `Ctrl+Meta+Q` is free everywhere and `Meta+Q` is reserved on the Mac only.
    #[must_use]
    pub fn reserved(&self, shortcut: &Shortcut, platform: Platform) -> bool {
        self.entries.iter().any(|e| {
            e.platform.is_none_or(|p| p == platform) && e.shortcut.same_as(shortcut, platform)
        })
    }

    /// The one word a reserved key stands for: `Some` for a key of the [`FLOOR`] (Escape is `cancel`), `None` for any other key, also a
    /// key only the data reserves. The shipped key map may bind a floor key to this word and to no other; a person's layer binds none.
    #[must_use]
    pub fn fixed_word(shortcut: &Shortcut, platform: Platform) -> Option<&'static str> {
        FLOOR
            .iter()
            .zip(FLOOR_WORDS)
            .find(|(key, _)| {
                Shortcut::parse(key).is_ok_and(|floor| floor.same_as(shortcut, platform))
            })
            .map(|(_, word)| word)
    }

    /// The reserved keys as stored text, each once, the ones for one platform included.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::with_capacity(self.entries.len());
        for e in &self.entries {
            let text = e.shortcut.aria();
            if !out.contains(&text) {
                out.push(text);
            }
        }
        out
    }
}

impl Default for ReservedKeys {
    fn default() -> Self {
        Self::standard()
    }
}

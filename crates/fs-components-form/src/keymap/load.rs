//! Reading and checking `data/key-actions.toml`.
//!
//! Pattern: Parse, don't validate – every word, kind and chord of the file becomes a checked value here, once; the five checks of the
//! load (unknown word, two words on one chord, a handled word without a chord, a chord for a word the kind does not handle, the
//! floor for a person) are what the kit rows hold with mutants.

use fs_kernel_types::contract_name::CommandWord;
use std::collections::{BTreeMap, BTreeSet};

use fs_components_commands::{Platform, ReservedKeys, Shortcut};

use super::map::{Chords, KeyMap, KindRow};
use super::{Chord, Family, KeyMapError, PrimaryIs, WidgetKind, parse_word};

fn shape(what: &str) -> KeyMapError {
    KeyMapError::Shape(what.to_owned())
}

fn table<'a>(value: &'a toml::Value, what: &str) -> Result<&'a toml::Table, KeyMapError> {
    value.as_table().ok_or_else(|| shape(what))
}

fn texts(value: &toml::Value, what: &str) -> Result<Vec<String>, KeyMapError> {
    let list = value.as_array().ok_or_else(|| shape(what))?;
    list.iter()
        .map(|v| v.as_str().map(str::to_owned).ok_or_else(|| shape(what)))
        .collect()
}

impl KeyMap {
    /// Read a key map from TOML text for `platform`, with every check of the load.
    ///
    /// # Errors
    /// The first [`KeyMapError`] the text earns.
    pub fn from_toml(text: &str, platform: Platform) -> Result<Self, KeyMapError> {
        let root: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| shape(e.message()))?;
        let primary = primary_of(&root, platform)?;
        let families = families_of(&root)?;
        let default = chords_of(
            root.get("default"),
            (primary, platform),
            &families,
            "[default]",
        )?;
        let mut kinds = BTreeMap::new();
        if let Some(all) = root.get("kind") {
            for (name, row) in table(all, "[kind]")? {
                let kind = WidgetKind::parse(name)?;
                let row = table(row, "[kind.<name>]")?;
                let handles = row
                    .get("handles")
                    .map(|h| texts(h, "handles"))
                    .transpose()?
                    .unwrap_or_default()
                    .iter()
                    .map(|w| word_of(w, &families))
                    .collect::<Result<BTreeSet<_>, _>>()?;
                let keys = chords_of(row.get("keys"), (primary, platform), &families, name)?;
                if let Some((chord, word)) = keys.iter().find(|(_, w)| !handles.contains(w)) {
                    return Err(KeyMapError::NotHandled(format!("{name}: {chord:?} {word}")));
                }
                kinds.insert(kind, KindRow { handles, keys });
            }
        }
        let map = Self {
            platform,
            primary,
            families,
            default,
            kinds,
            person: BTreeMap::new(),
        };
        map.check_every_handled_word_has_a_chord()?;
        Ok(map)
    }

    /// Every word a kind handles must have a chord: the kind's own or the default's.
    fn check_every_handled_word_has_a_chord(&self) -> Result<(), KeyMapError> {
        for (kind, row) in &self.kinds {
            for word in &row.handles {
                let own = row.keys.iter().map(|(_, w)| w);
                let mut reachable = own.chain(
                    self.default
                        .iter()
                        .filter(|(c, _)| !row.keys.iter().any(|(k, _)| k == c))
                        .map(|(_, w)| w),
                );
                if !reachable.any(|w| w == word) {
                    return Err(KeyMapError::NoChord(format!("{}: {word}", kind.as_str())));
                }
            }
        }
        Ok(())
    }
}

fn primary_of(root: &toml::Table, platform: Platform) -> Result<PrimaryIs, KeyMapError> {
    let row = root
        .get("primary")
        .ok_or_else(|| shape("[primary]"))
        .and_then(|v| table(v, "[primary]"))?;
    let name = match platform {
        Platform::Mac => "mac",
        Platform::Windows => "windows",
        _ => "linux",
    };
    match row.get(name).and_then(toml::Value::as_str) {
        Some("control") => Ok(PrimaryIs::Control),
        Some("meta") => Ok(PrimaryIs::Meta),
        _ => Err(shape("[primary] row")),
    }
}

fn families_of(root: &toml::Table) -> Result<BTreeMap<CommandWord, Family>, KeyMapError> {
    let words = root
        .get("words")
        .ok_or_else(|| shape("[words]"))
        .and_then(|v| table(v, "[words]"))?;
    let mut out = BTreeMap::new();
    for (key, family) in [
        ("navigation", Family::Navigation),
        ("object-action", Family::ObjectAction),
    ] {
        for text in texts(words.get(key).ok_or_else(|| shape(key))?, key)? {
            let word = parse_word(&text)?;
            if out.insert(word, family).is_some() {
                return Err(KeyMapError::TwoFamilies(text));
            }
        }
    }
    Ok(out)
}

fn word_of(
    text: &str,
    families: &BTreeMap<CommandWord, Family>,
) -> Result<CommandWord, KeyMapError> {
    let word = parse_word(text)?;
    if families.contains_key(&word) {
        Ok(word)
    } else {
        Err(KeyMapError::UnknownWord(text.to_owned()))
    }
}

/// The chords of one table; a key of the floor (the window's own keys) is accepted for its one word only.
fn chords_of(
    value: Option<&toml::Value>,
    (primary, platform): (PrimaryIs, Platform),
    families: &BTreeMap<CommandWord, Family>,
    what: &str,
) -> Result<Chords, KeyMapError> {
    let mut out: Chords = Vec::new();
    let Some(value) = value else {
        return Ok(out);
    };
    for (spelling, word) in table(value, what)? {
        let word = word
            .as_str()
            .ok_or_else(|| shape(what))
            .and_then(|w| word_of(w, families))?;
        let shortcut =
            Shortcut::parse(spelling).map_err(|_| KeyMapError::BadChord(spelling.clone()))?;
        // a key of the window itself may stand in the shipped map for its ONE word only (Escape is `cancel`), never for another
        if ReservedKeys::floor().reserved(&shortcut, platform)
            && ReservedKeys::fixed_word(&shortcut, platform) != Some(word.to_string().as_str())
        {
            return Err(KeyMapError::Reserved(format!("{what}: {spelling}")));
        }
        let chord = Chord::parse(spelling, primary)?;
        if out.iter().any(|(c, _)| *c == chord) {
            return Err(KeyMapError::DuplicateChord(format!("{what}: {spelling}")));
        }
        out.push((chord, word));
    }
    Ok(out)
}

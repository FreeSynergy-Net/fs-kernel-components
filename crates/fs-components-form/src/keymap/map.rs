//! [`KeyMap`]: the layers default -> kind -> person, and the one question a widget's adapter asks.
//!
//! Pattern: Value Object over a Chain of layers – `word_for` asks the person's layer, then the kind's own chords, then the default map;
//! the answer is a word only when the kind HANDLES it (a word the kind does not list is left to the container or the window).
//! Built and checked at load ([`KeyMap::from_toml`]); a person's layer is laid over with [`KeyMap::with_layer`] and refused on the
//! reserved floor. The person layer has its shape here; reading it from the settings is the next wave.

use fs_kernel_types::contract_name::CommandWord;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use fs_components_commands::{Platform, ReservedKeys, Shortcut};

use super::{Acts, Chord, Family, KeyMapError, ObjectActions, PrimaryIs, WidgetKind, parse_word};
use crate::key::{Handled, KeyEvent};

/// Chords with their words, in the order of the file.
pub(super) type Chords = Vec<(Chord, CommandWord)>;

/// One kind's row: the words it handles and the chords it adds or replaces.
#[derive(Clone, Debug, Default)]
pub(super) struct KindRow {
    pub(super) handles: BTreeSet<CommandWord>,
    pub(super) keys: Chords,
}

/// What a press means to a kind of widget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meaning {
    /// A navigation word: the widget handles it.
    Word(CommandWord),
    /// An object-action word: the bound workflow starts, the widget never handles it.
    Object(CommandWord),
    /// Not bound for this kind: the container or the window has the key.
    Free,
}

/// A layer laid over the map: today the person's own chords for one kind (`fs.keys.<kind>`, spelled and unchecked until laid).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    kind: WidgetKind,
    entries: Vec<(String, String)>,
}

impl Layer {
    /// The person's chords for `kind`: `(chord spelling, word)` pairs, checked by [`KeyMap::with_layer`].
    #[must_use]
    pub fn person(kind: WidgetKind, entries: Vec<(String, String)>) -> Self {
        Self { kind, entries }
    }
}

/// The key map: default, per-kind and person layers.
#[derive(Clone, Debug)]
pub struct KeyMap {
    pub(super) platform: Platform,
    pub(super) primary: PrimaryIs,
    pub(super) families: BTreeMap<CommandWord, Family>,
    pub(super) default: Chords,
    pub(super) kinds: BTreeMap<WidgetKind, KindRow>,
    pub(super) person: BTreeMap<WidgetKind, Chords>,
}

fn find<'a>(chords: &'a Chords, chord: &Chord) -> Option<&'a CommandWord> {
    chords.iter().find(|(c, _)| c == chord).map(|(_, w)| w)
}

/// The shipped file.
const SHIPPED: &str = include_str!("../../data/key-actions.toml");

impl KeyMap {
    /// The map that binds nothing (what stands if the shipped file were ever unreadable: every key stays with the container).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            platform: Platform::current(),
            primary: PrimaryIs::Control,
            families: BTreeMap::new(),
            default: Vec::new(),
            kinds: BTreeMap::new(),
            person: BTreeMap::new(),
        }
    }

    /// The shipped map for this platform, shared (the default every handle and `DrawCtx` starts with).
    #[must_use]
    pub fn standard() -> Arc<Self> {
        static STANDARD: OnceLock<Arc<KeyMap>> = OnceLock::new();
        Arc::clone(STANDARD.get_or_init(|| {
            Arc::new(
                Self::shipped(Platform::current()).unwrap_or_else(|refused| {
                    // Once (the map is built once): every key would stay dead, so say why.
                    eprintln!("key map: the shipped file is refused, no key is bound: {refused}");
                    Self::empty()
                }),
            )
        }))
    }

    /// The shipped file read for `platform`.
    ///
    /// # Errors
    /// [`KeyMapError`] when the shipped file is refused (a kit row holds it to be none).
    pub fn shipped(platform: Platform) -> Result<Self, KeyMapError> {
        Self::from_toml(SHIPPED, platform)
    }

    /// Which family a word is in; `None` for a word the vocabulary does not list.
    #[must_use]
    pub fn family_of(&self, word: &CommandWord) -> Option<Family> {
        self.families.get(word).copied()
    }

    /// Every word of the vocabulary with its family, in word order.
    pub fn words(&self) -> impl Iterator<Item = (&CommandWord, Family)> {
        self.families.iter().map(|(word, family)| (word, *family))
    }

    /// The words `kind` handles.
    #[must_use]
    pub fn handled(&self, kind: &WidgetKind) -> Vec<CommandWord> {
        self.kinds
            .get(kind)
            .map(|row| row.handles.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// The word `chord` means to `kind`: the person's chord, else the kind's own, else the default; only a word the kind handles.
    #[must_use]
    pub fn word_for(&self, kind: &WidgetKind, chord: &Chord) -> Option<CommandWord> {
        let row = self.kinds.get(kind)?;
        let word = self
            .person
            .get(kind)
            .and_then(|p| find(p, chord))
            .or_else(|| find(&row.keys, chord))
            .or_else(|| find(&self.default, chord))?;
        row.handles.contains(word).then(|| word.clone())
    }

    /// What a press means to `kind`.
    #[must_use]
    pub fn resolve(&self, kind: &WidgetKind, event: &KeyEvent) -> Meaning {
        match self.word_for(kind, &Chord::of(event)) {
            None => Meaning::Free,
            Some(word) => match self.family_of(&word) {
                Some(Family::ObjectAction) => Meaning::Object(word),
                _ => Meaning::Word(word),
            },
        }
    }

    /// Tell a press to whoever it is for: a navigation word goes to `acts`, an object-action word starts the bound workflow through
    /// `objects` and never reaches `acts`. Answers whether the press was used.
    pub fn route(
        &self,
        kind: &WidgetKind,
        event: &KeyEvent,
        acts: &mut dyn Acts,
        objects: &dyn ObjectActions,
    ) -> Handled {
        match self.resolve(kind, event) {
            Meaning::Word(word) => acts.act(word),
            Meaning::Object(word) => objects.start(&word),
            Meaning::Free => false,
        }
    }

    /// This map with `layer` laid over it (the person's chords for one kind replace the earlier ones of that kind).
    ///
    /// # Errors
    /// [`KeyMapError::Reserved`] for a chord of the floor (Tab, Shift+Tab, F1, F6, F10, Escape ...), [`KeyMapError::UnknownWord`],
    /// [`KeyMapError::NotHandled`] for a word the kind does not handle, [`KeyMapError::DuplicateChord`], [`KeyMapError::BadChord`].
    pub fn with_layer(&self, layer: Layer) -> Result<Self, KeyMapError> {
        let row = self
            .kinds
            .get(&layer.kind)
            .ok_or_else(|| KeyMapError::BadKind(layer.kind.as_str().to_owned()))?;
        let floor = ReservedKeys::floor();
        let mut chords: Chords = Vec::with_capacity(layer.entries.len());
        for (spelling, text) in &layer.entries {
            let shortcut =
                Shortcut::parse(spelling).map_err(|_| KeyMapError::BadChord(spelling.clone()))?;
            if floor.reserved(&shortcut, self.platform) {
                return Err(KeyMapError::Reserved(spelling.clone()));
            }
            let chord = Chord::parse(spelling, self.primary)?;
            let word = parse_word(text)?;
            if !self.families.contains_key(&word) {
                return Err(KeyMapError::UnknownWord(text.clone()));
            }
            if !row.handles.contains(&word) {
                return Err(KeyMapError::NotHandled(text.clone()));
            }
            if find(&chords, &chord).is_some() {
                return Err(KeyMapError::DuplicateChord(spelling.clone()));
            }
            chords.push((chord, word));
        }
        let mut out = self.clone();
        out.person.insert(layer.kind, chords);
        Ok(out)
    }
}

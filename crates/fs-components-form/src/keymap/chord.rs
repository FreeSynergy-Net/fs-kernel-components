//! A chord: a key with the modifiers held. The left side of every entry of the key map.
//!
//! Pattern: Value Object + Adapter – a chord is parsed ONCE from its stored spelling (the shortcut text of `fs-components-commands`,
//! `Primary+S`, `Shift+ArrowUp`), with `Primary` resolved by the platform table of the data file; a press ([`KeyEvent`]) becomes a
//! chord to be looked up. This file and `key.rs` are the only places that turn a spelling into a [`Key`].

use fs_components_commands::{Modifiers, Shortcut};

use super::KeyMapError;
use crate::key::{Key, KeyEvent};

/// A key and the modifiers held with it.
#[allow(clippy::struct_excessive_bools)] // four independent modifier keys
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    /// The key.
    pub key: Key,
    /// Shift held.
    pub shift: bool,
    /// Control held.
    pub ctrl: bool,
    /// Alt held.
    pub alt: bool,
    /// Meta (Cmd on the Mac) held.
    pub meta: bool,
}

/// Which modifier `Primary` is, on the platform the map is read for (a row of the data file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimaryIs {
    /// Control (Linux, Windows).
    Control,
    /// Meta, the Cmd key (the Mac).
    Meta,
}

impl Chord {
    /// The chord of a press.
    #[must_use]
    pub fn of(event: &KeyEvent) -> Self {
        Self {
            key: event.key,
            shift: event.shift,
            ctrl: event.ctrl,
            alt: event.alt,
            meta: false,
        }
    }

    /// The chord of a stored spelling, `Primary` being `primary`.
    ///
    /// # Errors
    /// [`KeyMapError::BadChord`] when the text is no shortcut or names no key the adapter knows.
    pub fn parse(text: &str, primary: PrimaryIs) -> Result<Self, KeyMapError> {
        let bad = || KeyMapError::BadChord(text.to_owned());
        let shortcut = Shortcut::parse(text).map_err(|_| bad())?;
        let key = Key::from_name(shortcut.key()).ok_or_else(bad)?;
        let m: Modifiers = shortcut.modifiers();
        Ok(Self {
            key,
            shift: m.shift,
            ctrl: m.control || (m.primary && primary == PrimaryIs::Control),
            alt: m.alt,
            meta: m.meta || (m.primary && primary == PrimaryIs::Meta),
        })
    }
}

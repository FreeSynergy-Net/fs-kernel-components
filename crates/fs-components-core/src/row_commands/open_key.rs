//! The key of `open` on a row, read from the shared set of shortcuts.
//!
//! Pattern: Specification over data - "is this press the key of `open`?" is answered from the command `app.open-row` of
//! `fs_components_commands::standard_commands()` (default Primary+Enter), never from a key written here. Keyboard parity of the
//! double click: Enter and a single click stay `activate`.

use std::sync::OnceLock;

use fs_components_commands::standard::OPEN_ROW;
use fs_components_commands::{Modifiers, Platform, Shortcut, standard_commands};

use fs_components_form::key::{Key, KeyEvent};

/// The name of a key as a shortcut spells it; `None` = a key no shortcut of the shared set names here.
fn name_of(key: Key) -> Option<&'static str> {
    match key {
        Key::Enter => Some("Enter"),
        Key::Space => Some("Space"),
        Key::Escape => Some("Escape"),
        Key::Delete => Some("Delete"),
        Key::Backspace => Some("Backspace"),
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::PageUp => Some("PageUp"),
        Key::PageDown => Some("PageDown"),
        Key::Up => Some("ArrowUp"),
        Key::Down => Some("ArrowDown"),
        Key::Left => Some("ArrowLeft"),
        Key::Right => Some("ArrowRight"),
        _ => None,
    }
}

/// Is `event` the key of the gesture `open`? A press of the toolkit has one `ctrl` for the primary key (Ctrl, Cmd on a Mac), so it
/// is compared as `Primary`.
pub fn is_open(event: &KeyEvent) -> bool {
    let Some(name) = name_of(event.key) else {
        return false;
    };
    let press = Shortcut::new(
        Modifiers {
            primary: event.ctrl,
            alt: event.alt,
            shift: event.shift,
            ..Modifiers::default()
        },
        name,
    );
    let Ok(press) = press else {
        return false;
    };
    keys()
        .iter()
        .any(|shortcut| shortcut.same_as(&press, Platform::Linux))
}

/// The shortcuts of `open`, read once from the shared set.
fn keys() -> &'static [Shortcut] {
    static KEYS: OnceLock<Vec<Shortcut>> = OnceLock::new();
    KEYS.get_or_init(|| {
        standard_commands()
            .get(&OPEN_ROW.into())
            .map(|c| c.shortcuts.clone())
            .unwrap_or_default()
    })
}

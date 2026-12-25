//! The words of the standard shell: its own menus, modifier keys and messages in German and English.
//!
//! Pattern: Factory over embedded `MessageFormat` 2 files (`shell/texts/en.mf2`, `shell/texts/de.mf2`, ADR 0057); the shell has
//! words of its own because ADR 0065 fixes its menus (Program, View, Help, Settings, Quit, About), so no program types them again
//! and a menu bar can never mix two languages. A language without a file comes in English. Only word tables: no toolkit type.

use fs_components_commands::{KeyNames, TextKey};
use fs_kernel_mf2::{Mf2Texts, Source, language_files};
use fs_kernel_words::{Args, Locale, TextId, Words};

/// The two language files of the shell; `fs_kernel_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = language_files!("shell/texts/en.mf2", "shell/texts/de.mf2");

/// The shell's words in `locale`.
pub fn shell_texts(locale: &Locale) -> Mf2Texts {
    Mf2Texts::new(TEXTS, locale)
}

/// The plain text of `id` in `texts` (no arguments).
pub fn say(texts: &Mf2Texts, id: &str) -> String {
    texts.say(&TextId::new(id), &Args::new()).text().to_owned()
}

/// The name of a language in that language (`Deutsch`); the tag itself for a language the shell has no name for.
pub fn language_name(texts: &Mf2Texts, language: &Locale) -> String {
    let id = format!("language-name-{}", language.as_str().to_ascii_lowercase());
    let said = Words::say(texts, &id.as_str().into(), &Args::new());
    if said.is_found() {
        said.text().to_owned()
    } else {
        language.to_string()
    }
}

/// The shell's own words (`shell-*` keys: the standard menus, "More options") in `locale`, as a function a program calls first in
/// the `say` of its model texts: `|key| if key.as_str().starts_with("shell-") { shell(key) } else { mine(key) }`. A key the
/// shell does not know comes back as itself.
pub fn shell_words(locale: &Locale) -> impl Fn(&TextKey) -> String + use<> {
    let texts = shell_texts(locale);
    move |key| {
        let said = Words::say(&texts, &key.as_str().into(), &Args::new());
        if said.is_found() {
            said.text().to_owned()
        } else {
            key.as_str().to_owned()
        }
    }
}

/// The words of the modifier keys in `locale`, from the shell's MF2 texts (`shell-key-*`); a language without a file comes in
/// English (ADR 0057).
pub fn key_names(locale: &Locale) -> KeyNames {
    let texts = shell_texts(locale);
    KeyNames::new(
        say(&texts, "shell-key-control"),
        say(&texts, "shell-key-alt"),
        say(&texts, "shell-key-shift"),
        say(&texts, "shell-key-meta"),
    )
    .key("Delete", say(&texts, "shell-key-delete"))
    .key("Backspace", say(&texts, "shell-key-backspace"))
    .key("PageUp", say(&texts, "shell-key-pageup"))
    .key("PageDown", say(&texts, "shell-key-pagedown"))
}

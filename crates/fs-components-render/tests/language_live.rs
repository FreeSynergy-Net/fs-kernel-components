//! The language of a running window follows `fs.shell.language` through the ONE registration `follow_all`, as theme and scheme do:
//! the value is WRITTEN to a settings store (as the settings program does), `Settings::refresh` tells the observers (as the shell
//! does), and the next build reads another language from the session surroundings. An unknown value keeps the old chain.
//!
//! One test body: the theme and the style in use are process wide.

use std::sync::Arc;

use blinc_theme::{ColorScheme, ThemeState};
use fs_components_render::{LanguageFollows, SessionSurroundings, chosen_style, follow_all};
use fs_components_styles::StyleId;
use fs_kernel_types::variants::LanguageChain;
use fs_kernel_types::{BasicValue, Language};
use fs_kernel_settings::{
    Catalog, Declares, LANGUAGE, MemoryStore, NoSystem, Place, ProgramName, Raw, SCHEME, STYLE,
    Scope, Settings, SettingsStore, ShellSettings,
};

fn key((owner, name): (&str, &str)) -> fs_kernel_settings::SettingKey {
    fs_kernel_settings::SettingKey::new(
        &fs_kernel_settings::Owner::new(fs_kernel_settings::OwnerKind::Framework, owner).expect("owner"),
        name,
    )
    .expect("key")
}

fn write(store: &MemoryStore, which: (&str, &str), word: &str) {
    store
        .write(
            &Scope::General,
            Place::Profile,
            0,
            &key(which),
            Some(&Raw::Str(word.to_owned())),
        )
        .expect("written");
}

fn wanted(around: &SessionSurroundings) -> Vec<String> {
    around
        .languages()
        .wanted()
        .iter()
        .map(BasicValue::canonical)
        .collect()
}

#[test]
fn language_theme_and_scheme_follow_through_one_registration() {
    let names: Vec<String> = StyleId::ALL.iter().map(|s| s.name().to_owned()).collect();
    let declared = ShellSettings::new(names, "admin".to_owned(), Vec::new(), "standard".to_owned())
        .declarations()
        .expect("declarations");
    let store = MemoryStore::default();
    let settings = Settings::open(
        ProgramName::new("tasks").expect("program"),
        Catalog::of(declared).expect("catalog"),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    // the host starts on English (its environment); the one registration follows all keys
    let start = LanguageChain::new(vec![Language::parse("en").expect("en")]);
    let around = SessionSurroundings::new(start);
    let _style = follow_all("", false, &settings, &around);
    assert_eq!(wanted(&around), ["en"]);

    // a change of the language: the next build reads the other chain, English stays the last stage
    write(&store, LANGUAGE, "de-AT");
    settings.refresh();
    assert_eq!(wanted(&around), ["de-AT", "en"]);

    // an unknown value in the store: the settings layer answers its default (`en`), the chain is never blank
    write(&store, LANGUAGE, "not a language!");
    settings.refresh();
    assert_eq!(wanted(&around), ["en"]);
    // a value that reaches the follower and is no language keeps the chain the window has
    write(&store, LANGUAGE, "de");
    settings.refresh();
    let follower = LanguageFollows::new(around.clone());
    assert!(!follower.apply(
        "fs.shell.language",
        &fs_kernel_settings::Value::Text("zz zz!".into())
    ));
    assert!(!follower.apply("fs.shell.language", &fs_kernel_settings::Value::Flag(true)));
    assert_eq!(wanted(&around), ["de", "en"]);

    // the same registration moves the theme and the scheme
    write(&store, STYLE, "craft");
    write(&store, SCHEME, "dark");
    settings.refresh();
    assert_eq!(chosen_style(), Some(StyleId::Craft));
    assert_eq!(ThemeState::get().scheme(), ColorScheme::Dark);
    write(&store, STYLE, "admin");
    write(&store, SCHEME, "light");
    settings.refresh();
    assert_eq!(chosen_style(), Some(StyleId::Admin));
    assert_eq!(ThemeState::get().scheme(), ColorScheme::Light);

    // and a language change after that still lands (one mechanism, not four)
    write(&store, LANGUAGE, "fr");
    settings.refresh();
    assert_eq!(wanted(&around), ["fr", "en"]);
}

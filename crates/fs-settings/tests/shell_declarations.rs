//! The declarations of the shell as they were written in code, pinned while they move into `catalog/settings.toml`:
//! same keys, order, kinds, limits, defaults, groups and places, so every stored value reads as before.
//!
//! Pattern: Characterization test of a [`Declares`] object.

use fs_components_words::WEEK_START_CHOICES;
use fs_settings::{Declaration, Declares, GroupId, Kind, Pace, SettingKey, ShellSettings, Value};
use fs_types::{BasicValue, Language, TimeZoneName};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

fn decl(key: &str, kind: Kind, default: Value, group: &str) -> Declaration {
    Declaration::new(
        SettingKey::parse(key).unwrap(),
        kind,
        default,
        GroupId::new(group).unwrap(),
    )
}

fn choice(list: &[&str]) -> Kind {
    Kind::Choice { keys: words(list) }
}

fn word(w: &str) -> Value {
    Value::Choice(w.to_owned())
}

#[test]
fn the_shell_declares_what_it_always_declared() {
    // the default is not the first name: the installed order stays, nothing is moved to the front
    let shell = ShellSettings::new(
        words(&["paper", "calm"]),
        "calm".to_owned(),
        words(&["wide", "narrow"]),
        "narrow".to_owned(),
    );
    let old = vec![
        decl(
            "fs.shell.language",
            Kind::Language,
            Value::Language(Language::parse("en").unwrap()),
            "language",
        ),
        decl(
            "fs.look.style",
            choice(&["paper", "calm"]),
            word("calm"),
            "look",
        ),
        decl(
            "fs.look.scheme",
            choice(&["light", "dark"]),
            word("light"),
            "look",
        ),
        decl(
            "fs.shell.frontend",
            choice(&["wide", "narrow"]),
            word("narrow"),
            "look",
        ),
        decl(
            "fs.shell.refresh-ms",
            Kind::Whole {
                min: i64::try_from(Pace::MIN_MS).unwrap(),
                max: i64::try_from(Pace::MAX_MS).unwrap(),
            },
            Value::Whole(i64::try_from(Pace::DEFAULT_MS).unwrap()),
            "system",
        )
        .per_device(),
        decl(
            "fs.shell.week-start",
            choice(&WEEK_START_CHOICES),
            word("auto"),
            "language",
        ),
        decl(
            "fs.time.zone",
            Kind::Zone,
            Value::Zone(TimeZoneName::parse("UTC").unwrap()),
            "time",
        ),
    ];
    assert_eq!(shell.declarations().unwrap(), old);
}

#[test]
fn a_default_that_is_not_installed_is_still_refused() {
    let shell = ShellSettings::new(
        words(&["paper"]),
        "gone".to_owned(),
        words(&["wide"]),
        "wide".to_owned(),
    );
    let all = shell.declarations().unwrap();
    assert!(fs_settings::Catalog::of(all).is_err());
}

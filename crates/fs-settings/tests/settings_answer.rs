//! `app.settings` is answered with data: groups, entries, defaults; empty is valid, an unknown key gives an empty list.

use fs_settings::{
    CatalogFile, ChoiceSource, Kind, Owner, OwnerKind, Raw, SETTINGS_COMMAND, ScopedView,
    SettingsAnswer,
};

const FILE: &str = include_str!("data/answer_settings.toml");

struct Names;
impl ChoiceSource for Names {
    fn choices(&self, _from: &str) -> Option<Vec<String>> {
        Some(vec!["one".into(), "two".into()])
    }
}

/// The ids of the groups and the keys of their entries: what two answers must agree on.
fn shape(view: &ScopedView) -> Vec<(String, Vec<String>)> {
    view.groups()
        .iter()
        .map(|g| {
            (
                g.id().as_str().to_owned(),
                g.entries()
                    .iter()
                    .map(|e| e.key().as_str().to_owned())
                    .collect(),
            )
        })
        .collect()
}

fn answer() -> SettingsAnswer {
    let file = CatalogFile::parse(FILE, "fs-starter")
        .expect("the starter file parses")
        .fill(&Names)
        .expect("filled");
    SettingsAnswer::from_files(&[&file]).expect("gathers")
}

#[test]
fn the_command_is_app_settings() {
    assert_eq!(SETTINGS_COMMAND, "app.settings");
}

#[test]
fn every_group_comes_back_with_declarations_and_defaults() {
    let view = answer().answer(None);
    let ids: Vec<&str> = view.groups().iter().map(|g| g.id().as_str()).collect();
    assert_eq!(ids, ["ai", "look", "open", "system"]);
    let open = &view.groups()[2];
    assert_eq!(open.label_key().as_str(), "setting-group-open");
    let d = open.entries()[0].declaration();
    assert_eq!(d.key.as_str(), "fs.open.when-open");
    assert_eq!(d.default.to_raw(), Raw::Str("ask".into()));
    assert!(matches!(Kind::from(&d.kind), Kind::Choice { keys } if keys.len() == 4));
    let ai = view.groups()[0].entries()[0].declaration();
    assert_eq!(ai.default.to_raw(), Raw::Bool(false));
    assert!(matches!(ai.place, fs_settings::Place::Device) && ai.human_only);
    assert_eq!(ai.label_key(), "setting-label-fs-mcp-enabled");
    assert!(view.groups()[1].entries().len() > 1);
}

#[test]
fn an_empty_catalog_is_an_empty_list_not_an_error() {
    assert!(SettingsAnswer::default().answer(None).groups().is_empty());
    let none =
        CatalogFile::parse("version = \"0.1\"\nsetting = []\n", "empty").expect("empty is valid");
    let got = SettingsAnswer::from_files(&[&none])
        .expect("ok")
        .answer(None);
    assert!(got.groups().is_empty());
}

#[test]
fn a_setting_key_gives_only_that_entry() {
    let view = answer().answer(Some("fs.open.when-open"));
    assert_eq!(view.groups().len(), 1);
    assert_eq!(view.groups()[0].id().as_str(), "open");
    assert_eq!(view.groups()[0].entries().len(), 1);
}

#[test]
fn a_group_id_gives_only_that_group() {
    let view = answer().answer(Some("look"));
    assert_eq!(view.groups().len(), 1);
    assert_eq!(view.groups()[0].id().as_str(), "look");
    assert!(view.groups()[0].entries().len() > 1);
}

#[test]
fn an_unknown_key_is_an_empty_list() {
    assert!(answer().answer(Some("fs.nothing.here")).groups().is_empty());
}

fn owner(text: &str) -> Owner {
    let (prefix, name) = text.split_once('.').expect("prefix.name");
    let kind = OwnerKind::all()
        .into_iter()
        .find(|k| k.prefix() == prefix)
        .expect("a kind");
    Owner::new(kind, name).expect("a name")
}

#[test]
fn an_owner_gives_only_its_own_keys() {
    let view = answer().answer_for(Some(&owner("fs.look")), None);
    assert_eq!(view.groups().len(), 1);
    assert_eq!(view.groups()[0].id().as_str(), "look");
    assert!(
        view.groups()[0]
            .entries()
            .iter()
            .all(|e| e.key().as_str().starts_with("fs.look."))
    );
}

#[test]
fn a_foreign_owner_is_an_empty_list() {
    assert!(
        answer()
            .answer_for(Some(&owner("program.tasks")), None)
            .groups()
            .is_empty()
    );
    // `fs.lo` is a prefix of the text of `fs.look`, but no owner of it.
    assert!(
        answer()
            .answer_for(Some(&owner("fs.lo")), None)
            .groups()
            .is_empty()
    );
}

#[test]
fn no_owner_is_all_and_answer_is_answer_for_none() {
    let a = answer();
    assert_eq!(shape(&a.answer_for(None, None)), shape(&a.answer(None)));
    assert_eq!(
        shape(&a.answer_for(None, Some("look"))),
        shape(&a.answer(Some("look")))
    );
}

#[test]
fn the_key_narrows_inside_the_owner_and_not_across_owners() {
    let a = answer();
    let open = owner("fs.open");
    assert_eq!(
        shape(&a.answer_for(Some(&open), Some("fs.open.when-open"))),
        shape(&a.answer(Some("fs.open.when-open")))
    );
    assert!(
        a.answer_for(Some(&open), Some("fs.look.theme"))
            .groups()
            .is_empty()
    );
}

//! Tests: the theme contract behaves as it did in the catalogs: one rule of a name, a ref reads its origin, memory lists without parts,
//! layers never replace in silence.

use fs_components_theme_contract::{
    Layered, MemoryRegistry, Origin, ThemeError, ThemeKind, ThemeName, ThemeRef, ThemeRegistry,
    is_valid_name,
};

fn name(text: &str) -> ThemeName {
    ThemeName::parse(text).expect("a name")
}

fn memory() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, &name("soft"), "a")
        .with(ThemeKind::Style, &name("soft.light"), "l")
        .with(ThemeKind::Style, &name("paper"), "p")
}

#[test]
fn the_rule_of_a_name_is_one() {
    for bad in ["", ".hidden", "a/b", "a\\b", "a,b", "a@user", "a b"] {
        assert!(!is_valid_name(bad), "{bad:?}");
        assert!(ThemeName::parse(bad).is_err(), "{bad:?}");
    }
    assert!(is_valid_name("soft.light"));
}

#[test]
fn a_ref_reads_its_origin() {
    let r = ThemeRef::parse("soft@user").expect("a ref");
    assert_eq!((r.name.as_str(), r.origin), ("soft", Some(Origin::User)));
    assert_eq!(r.to_string(), "soft@user");
    assert_eq!(ThemeRef::parse("soft").expect("a ref").origin, None);
    assert!(ThemeRef::parse("a@b").is_err());
}

#[test]
fn memory_lists_without_parts_and_loads_parts() {
    let m = memory();
    assert_eq!(m.names(ThemeKind::Style), [name("paper"), name("soft")]);
    assert!(m.load(ThemeKind::Style, &name("soft.light")).is_ok());
    assert!(matches!(
        m.load(ThemeKind::Font, &name("soft")),
        Err(ThemeError::NotFound(_))
    ));
}

#[test]
fn layers_never_replace_in_silence() {
    let user = MemoryRegistry::new(Origin::User).with(ThemeKind::Style, &name("soft"), "mine");
    let both = Layered {
        system: memory(),
        user,
    };
    assert_eq!(both.entries(ThemeKind::Style).len(), 3);
    assert_eq!(
        both.load(ThemeKind::Style, &name("soft"))
            .expect("loads")
            .text,
        "a"
    );
    let mine = ThemeRef::parse("soft@user").expect("a ref");
    assert_eq!(
        both.load_from(ThemeKind::Style, &mine).expect("loads").text,
        "mine"
    );
    assert!(ThemeKind::from_word("icon-set").is_some());
}

//! 9-P1: the kinds know how they are found and combined; the registry has an index, a key with a source, and works through a reference.
//!
//! Pattern: none (tests). Against the public API only.

mod name_support;
#[allow(unused_imports)]
use name_support::{n, words};

use fs_components_styles::theme_registry::StyleName;
use fs_components_styles::{
    Layered, MemoryRegistry, Origin, Resolution, ThemeError, ThemeKind, ThemeRef, ThemeRegistry,
};

#[test]
fn every_kind_has_a_resolution_an_index_file_and_a_bottom() {
    let all: Vec<_> = ThemeKind::ALL
        .iter()
        .map(|k| (k.resolution(), k.index_file(), k.bottom()))
        .collect();
    assert_eq!(
        all,
        [
            (Resolution::Merge, "theme.toml", Some("admin")),
            (Resolution::FirstHit, "index.theme", Some("hicolor")),
            (Resolution::FirstHit, "index.theme", None),
            (Resolution::Merge, "theme.toml", None),
            (Resolution::FirstHit, "index.theme", Some("freedesktop")),
        ]
    );
}

#[test]
fn from_word_of_word_is_the_kind_for_all_and_a_stranger_is_none() {
    for kind in ThemeKind::ALL {
        assert_eq!(ThemeKind::from_word(kind.word()), Some(kind), "{kind:?}");
    }
    let keys: Vec<_> = ThemeKind::ALL.iter().map(|k| k.word()).collect();
    assert_eq!(keys, ["theme", "icon-set", "font", "motion", "sound"]);
    assert_eq!(ThemeKind::from_word("Theme"), None);
    assert_eq!(ThemeKind::from_word(""), None);
}

#[test]
fn the_default_index_is_not_found_and_a_memory_index_is_given_per_kind_and_name() {
    struct Bare;
    impl ThemeRegistry for Bare {
        fn names(&self, _: ThemeKind) -> Vec<StyleName> {
            Vec::new()
        }
        fn load(
            &self,
            _: ThemeKind,
            name: &StyleName,
        ) -> Result<fs_components_styles::ThemeFile, ThemeError> {
            Err(ThemeError::NotFound(ThemeRef::any(name.clone())))
        }
    }
    assert_eq!(
        Bare.index(ThemeKind::Style, &n("x")),
        Err(ThemeError::NotFound(ThemeRef::any(n("x"))))
    );
    assert_eq!(
        Bare.entries(ThemeKind::Style),
        Vec::<ThemeRef>::new(),
        "the default lists names"
    );

    let mem = MemoryRegistry::new(Origin::User)
        .with(ThemeKind::Style, &n("a"), "css")
        .with_index(ThemeKind::Style, &n("a"), "id = \"a\"");
    let index = mem.index(ThemeKind::Style, &n("a")).unwrap();
    assert_eq!(
        (index.origin, index.text.as_str()),
        (Origin::User, "id = \"a\"")
    );
    assert!(mem.index(ThemeKind::Motion, &n("a")).is_err());
    assert!(mem.index(ThemeKind::Style, &n("b")).is_err());
}

#[test]
fn a_reference_to_a_registry_is_a_registry() {
    fn names_of(reg: impl ThemeRegistry) -> Vec<String> {
        reg.names(ThemeKind::Style)
            .iter()
            .map(|x| x.as_str().to_owned())
            .collect()
    }
    let mem = MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, &n("a"), "css")
        .with_index(ThemeKind::Style, &n("a"), "i");
    assert_eq!(names_of(&mem), ["a"]);
    // laid over a borrowed registry
    let layered = Layered {
        system: &mem,
        user: MemoryRegistry::new(Origin::User).with(ThemeKind::Style, &n("b"), "css"),
    };
    assert_eq!(words(&layered.names(ThemeKind::Style)), ["a", "b"]);
    assert_eq!(layered.index(ThemeKind::Style, &n("a")).unwrap().text, "i");
    let dynamic: &dyn ThemeRegistry = &mem;
    assert_eq!(
        (&dynamic).load(ThemeKind::Style, &n("a")).unwrap().text,
        "css"
    );
}

#[test]
fn a_key_reads_name_and_source_and_a_bad_name_is_refused() {
    assert_eq!(ThemeRef::parse("soft"), Ok(ThemeRef::any(n("soft"))));
    assert_eq!(
        ThemeRef::parse("soft@user"),
        Ok(ThemeRef::of(n("soft"), Origin::User))
    );
    assert_eq!(
        ThemeRef::parse("soft@system"),
        Ok(ThemeRef::of(n("soft"), Origin::System))
    );
    // another source word is not a source: the `@` makes the name a bad name, refused at once
    assert!(ThemeRef::parse("soft@other").is_err());
    assert!(ThemeRef::parse("").is_err());
    for text in ["soft", "soft@user", "a.b@system"] {
        assert_eq!(ThemeRef::parse(text).unwrap().to_string(), text);
    }
}

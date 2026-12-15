//! The layers: a user source next to a system source; the user's theme never replaces the system's of the same name in silence.
//!
//! Pattern: none (tests). Against the public API only.

mod name_support;
#[allow(unused_imports)]
use name_support::{n, words};

use fs_components_styles::{
    Layered, MemoryRegistry, Origin, ThemeError, ThemeKind, ThemeRef, ThemeRegistry,
};

fn layered() -> Layered<MemoryRegistry, MemoryRegistry> {
    Layered {
        system: MemoryRegistry::new(Origin::System)
            .with(ThemeKind::Style, &n("admin"), "sys-admin")
            .with(ThemeKind::Style, &n("soft"), "sys-soft")
            .with(ThemeKind::IconSet, &n("lines"), "i"),
        user: MemoryRegistry::new(Origin::User)
            .with(ThemeKind::Style, &n("soft"), "user-soft")
            .with(ThemeKind::Style, &n("mine"), "user-mine"),
    }
}

#[test]
fn names_are_sorted_unique_and_per_kind() {
    let r = layered();
    assert_eq!(words(&r.names(ThemeKind::Style)), ["admin", "mine", "soft"]);
    assert_eq!(words(&r.names(ThemeKind::IconSet)), ["lines"]);
}

#[test]
fn entries_list_a_name_of_two_sources_twice_with_its_origin() {
    let r = layered();
    assert_eq!(
        r.entries(ThemeKind::Style),
        [
            ThemeRef::of(n("admin"), Origin::System),
            ThemeRef::of(n("mine"), Origin::User),
            ThemeRef::of(n("soft"), Origin::System),
            ThemeRef::of(n("soft"), Origin::User),
        ]
    );
}

#[test]
fn without_a_source_the_system_answers_and_the_user_is_named() {
    let r = layered();
    let soft = r.load(ThemeKind::Style, &n("soft")).unwrap();
    assert_eq!(
        (soft.origin, soft.text.as_str()),
        (Origin::System, "sys-soft")
    );
    let user = r
        .load_from(ThemeKind::Style, &ThemeRef::of(n("soft"), Origin::User))
        .unwrap();
    assert_eq!(
        (user.origin, user.text.as_str()),
        (Origin::User, "user-soft")
    );
    // a name only the user has is found without a source
    assert_eq!(
        r.load(ThemeKind::Style, &n("mine")).unwrap().origin,
        Origin::User
    );
    // a source that does not have the name does not borrow it from the other
    assert_eq!(
        r.load_from(ThemeKind::Style, &ThemeRef::of(n("admin"), Origin::User)),
        Err(ThemeError::NotFound(ThemeRef::any(n("admin"))))
    );
    assert_eq!(
        r.load_from(ThemeKind::Style, &ThemeRef::any(n("mine")))
            .unwrap()
            .origin,
        Origin::User
    );
}

#[test]
fn a_missing_layer_has_no_themes_and_no_source() {
    let r = Layered {
        system: MemoryRegistry::new(Origin::System).with(ThemeKind::Style, &n("a"), "x"),
        user: None::<MemoryRegistry>,
    };
    assert_eq!(
        r.entries(ThemeKind::Style),
        [ThemeRef::of(n("a"), Origin::System)]
    );
    assert!(
        r.load_from(ThemeKind::Style, &ThemeRef::of(n("a"), Origin::User))
            .is_err()
    );
    assert!(r.index(ThemeKind::Style, &n("a")).is_err());
}

#[test]
fn unknown_name_is_not_found() {
    assert_eq!(
        layered().load(ThemeKind::IconSet, &n("soft")),
        Err(ThemeError::NotFound(ThemeRef::any(n("soft"))))
    );
}

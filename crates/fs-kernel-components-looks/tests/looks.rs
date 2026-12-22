//! The base against two small looks of an invented kind (a number shown as words).
//!
//! Pattern: none (tests). Against the public API only.

use fs_kernel_components_looks::{Look, LookName, LookRefused, LookRegistry, looks_kit};
use fs_kernel_registry::{Keyed, Refused};
use fs_kernel_types::{CheckedName, TypeProblem};

struct Plain;
struct Loud;
struct Shouting(&'static str);

impl Keyed for Plain {
    fn key(&self) -> &'static str {
        "plain"
    }
}
impl Keyed for Loud {
    fn key(&self) -> &'static str {
        "loud"
    }
}
impl Keyed for Shouting {
    fn key(&self) -> &str {
        self.0
    }
}

impl Look for Plain {
    type Value = u32;
    type Shown = String;
    fn show(&self, value: &u32) -> String {
        value.to_string()
    }
}
impl Look for Loud {
    type Value = u32;
    type Shown = String;
    fn show(&self, value: &u32) -> String {
        format!("{value}!")
    }
}
impl Look for Shouting {
    type Value = u32;
    type Shown = String;
    fn show(&self, value: &u32) -> String {
        format!("{value}!!")
    }
}

fn registry() -> LookRegistry<u32, String> {
    LookRegistry::new(Box::new(Plain))
        .unwrap()
        .with(Box::new(Loud))
        .unwrap()
}

#[test]
fn a_word_finds_its_look() {
    let r = registry();
    assert_eq!(r.resolve("loud").look.show(&3), "3!");
    assert!(r.resolve("plain").unknown.is_none());
    assert_eq!(r.names(), ["loud", "plain"]);
}

#[test]
fn an_unknown_word_or_a_wrong_spelling_gives_the_default_look_and_the_notice() {
    let r = registry();
    for word in ["analog", "LOUD"] {
        let resolved = r.resolve(word);
        assert_eq!(resolved.look.show(&3), "3");
        let unknown = resolved.unknown.expect("a notice");
        assert_eq!(
            (unknown.asked.as_str(), unknown.used.as_str()),
            (word, "plain")
        );
    }
}

#[test]
fn a_second_look_under_a_taken_name_is_refused_and_a_wrong_name_too() {
    assert_eq!(
        registry().with(Box::new(Shouting("loud"))).err(),
        Some(LookRefused::Registry(Refused::Taken("loud".into())))
    );
    assert_eq!(
        registry().with(Box::new(Shouting("Loud"))).err(),
        Some(LookRefused::Name(TypeProblem::Character))
    );
}

#[test]
fn a_name_is_one_lower_case_word() {
    assert_eq!(LookName::parse("").err(), Some(TypeProblem::Empty));
    assert_eq!(LookName::parse("a b").err(), Some(TypeProblem::Character));
    assert_eq!(
        LookName::parse("Digits").err(),
        Some(TypeProblem::Character)
    );
    assert_eq!(
        LookName::parse("colour-icons.v2").unwrap().as_str(),
        "colour-icons.v2"
    );
}

#[test]
fn the_kit_passes_for_a_good_registry() {
    looks_kit(&registry(), &7);
}

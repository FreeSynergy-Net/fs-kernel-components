//! The base against two small looks of an invented kind (a number shown as words).
//!
//! Pattern: none (tests). Against the public API only.

use std::sync::Arc;

use fs_components_looks::{Look, LookName, LookNameError, LookRegistry, looks_kit};

struct Plain(LookName);
struct Loud(LookName);

impl Look for Plain {
    type Value = u32;
    type Shown = String;
    fn name(&self) -> &LookName {
        &self.0
    }
    fn show(&self, value: &u32) -> String {
        value.to_string()
    }
}

impl Look for Loud {
    type Value = u32;
    type Shown = String;
    fn name(&self) -> &LookName {
        &self.0
    }
    fn show(&self, value: &u32) -> String {
        format!("{value}!")
    }
}

fn registry() -> LookRegistry<u32, String> {
    LookRegistry::new(Arc::new(Plain(LookName::parse("plain").unwrap())))
        .with(Arc::new(Loud(LookName::parse("Loud").unwrap())))
}

#[test]
fn a_word_finds_its_look_whatever_its_case() {
    let r = registry();
    assert_eq!(r.resolve("LOUD").look.show(&3), "3!");
    assert!(r.resolve("plain").unknown.is_none());
    assert_eq!(r.names().len(), 2);
}

#[test]
fn an_unknown_word_gives_the_default_look_and_the_notice() {
    let r = registry();
    let resolved = r.resolve("analog");
    assert_eq!(resolved.look.show(&3), "3");
    let unknown = resolved.unknown.expect("a notice");
    assert_eq!((unknown.asked.as_str(), unknown.used.as_str()), ("analog", "plain"));
}

#[test]
fn a_name_is_one_word() {
    assert_eq!(LookName::parse(" "), Err(LookNameError::Empty));
    assert_eq!(LookName::parse("a b"), Err(LookNameError::NotOneWord));
    assert_eq!(LookName::parse("a/b"), Err(LookNameError::NotOneWord));
    assert_eq!(LookName::parse("Digits").unwrap().as_str(), "digits");
}

#[test]
fn the_kit_passes_for_a_good_registry() {
    looks_kit(&registry(), &7);
}

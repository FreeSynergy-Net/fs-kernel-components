//! The chooses-from rows over a long list searched by typing (the new user of the wrapper): seven entries, three to a page.
#![allow(clippy::pedantic)]

use std::sync::Arc;

use fs_components_form::capability::{Capabilities, ChoosesFrom, FixedCandidates, Pick, Picks};
use fs_components_form::component::{ItemKey, Mounted, check_chooses_from};
use fs_kernel_types::value_kind::Written;
use fs_kernel_types::{Choice, PageCursor};

fn key(word: &str) -> ItemKey {
    ItemKey::Choice(Choice::pick(word, &[word.to_owned()]).expect("word"))
}

fn long_list() -> FixedCandidates {
    let names = ["Anna", "Bernd", "Clara", "Dora", "Emil", "Frida", "Gustav"];
    FixedCandidates::new(
        names
            .iter()
            .map(|n| (key(&n.to_lowercase()), Written::new(n)))
            .collect(),
        3,
    )
}

struct Chooser(Picks);

impl Mounted for Chooser {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities::NONE.with_chooses_from(self)
    }
}

impl ChoosesFrom for Chooser {
    fn picks(&self) -> &Picks {
        &self.0
    }
}

#[test]
fn the_rows_are_green_for_a_fixed_list() {
    let chooser = Chooser(Picks::new(Pick::One, Arc::new(long_list())));
    assert_eq!(
        check_chooses_from(&chooser, &Written::new("RA"), &key("clara")),
        []
    );
}

#[test]
fn typing_keeps_the_names_that_hold_the_text_and_pages_follow() {
    let chooser = Chooser(Picks::new(Pick::One, Arc::new(long_list())));
    let picks = chooser.picks();
    let first = picks.candidates(None);
    assert_eq!(first.items.len(), 3);
    let next = first.next.expect("more");
    assert_eq!(next, PageCursor("3".to_owned()));
    assert_eq!(picks.candidates(Some(&next)).items.len(), 3);
    let _told = picks.narrow(&Written::new("e"));
    let names: Vec<ItemKey> = picks.candidates(None).items;
    assert_eq!(names, [key("bernd"), key("emil")]);
    let _told = picks.narrow(&Written::new("zzz"));
    assert!(picks.candidates(None).items.is_empty());
}

#[test]
fn a_rule_that_does_not_narrow_is_found() {
    // a source that ignores the typed text breaks the typing row
    struct Deaf;
    impl fs_components_form::capability::Candidates for Deaf {
        fn find(&self, _t: &Written, _f: Option<&PageCursor>) -> fs_kernel_types::Page<ItemKey> {
            fs_kernel_types::Page {
                items: vec![key("a"), key("b")],
                next: None,
            }
        }
    }
    let chooser = Chooser(Picks::new(Pick::One, Arc::new(Deaf)));
    assert_eq!(
        check_chooses_from(&chooser, &Written::new("a"), &key("a")).len(),
        1
    );
}

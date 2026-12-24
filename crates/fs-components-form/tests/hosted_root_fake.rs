//! The hosted-root contract works with no toolkit: the kit's fake root keeps what a host tells it and answers like a real root.
//!
//! Tests: the kit fake (`fs_components_form::hosted_root_kit::FakeRoot`) behind the port, through the trait object. Mutants: a `select`
//! that answers `true` for an unknown screen -> red; a `set_menus` that takes two entries of one id -> red; a `quit` that answers
//! `true` with no close request set -> red; a status set with a privacy that is not kept -> red.

use std::sync::{Arc, Mutex};

use fs_components_form::hosted_menu::{Menu, MenuEntry};
use fs_components_form::hosted_root::{HostedRoot, RootError, RootId};
use fs_components_form::hosted_root_kit::FakeRoot;
use fs_components_form::privacy::Privacy;
use fs_components_form::status::Status;

fn root() -> (Arc<FakeRoot>, Arc<dyn HostedRoot>) {
    let fake = Arc::new(FakeRoot::new(7, "T", &["main", "side"]));
    let root: Arc<dyn HostedRoot> = Arc::clone(&fake) as Arc<dyn HostedRoot>;
    (fake, root)
}

fn menu(ids: &[&str]) -> Menu {
    Menu::new(
        "File",
        ids.iter()
            .map(|id| MenuEntry::new(*id, id.to_uppercase()))
            .collect(),
    )
}

#[test]
fn a_fake_root_works_through_the_trait_object() {
    let (_fake, root) = root();
    assert!(root.set_title("A".to_owned()));
    assert!(!root.set_title("A".to_owned()));
    assert_eq!(root.title(), "A");
    assert!(!root.quit(), "no close request set: nothing was asked");
    root.set_quit(Box::new(|| {}));
    assert!(root.quit());
    assert_eq!(root.id(), RootId(7));
}

#[test]
fn select_knows_only_the_screens_it_was_made_with() {
    let (fake, root) = root();
    assert!(root.select("side"));
    assert_eq!(fake.selected().as_deref(), Some("side"));
    assert!(!root.select("elsewhere"));
    assert_eq!(
        fake.selected().as_deref(),
        Some("side"),
        "a refused select changes nothing"
    );
}

#[test]
fn the_status_keeps_its_words_and_its_privacy() {
    let (fake, root) = root();
    root.set_status(Some(Status::Problem("bad".to_owned())));
    assert_eq!(root.status(), Some(Status::Problem("bad".to_owned())));
    assert_eq!(fake.status_privacy(), Some(Privacy::Open));
    root.set_status_with(Some(Status::Info("x".to_owned())), Privacy::default());
    root.set_status(None);
    assert_eq!(root.status(), None);
}

#[test]
fn menus_go_in_and_a_choice_reaches_the_host() {
    let (fake, root) = root();
    assert!(!fake.choose("open"), "no menus yet: nobody to tell");
    let chosen = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&chosen);
    root.set_menus(
        vec![menu(&["open", "save"])],
        Box::new(move |id| seen.lock().unwrap().push(id.to_owned())),
    )
    .unwrap();
    assert_eq!(fake.menus().len(), 1);
    assert!(fake.choose("save"));
    assert_eq!(*chosen.lock().unwrap(), ["save"]);
}

#[test]
fn two_entries_of_one_id_are_refused_and_nothing_changes() {
    let (fake, root) = root();
    let err = root
        .set_menus(vec![menu(&["a", "b"]), menu(&["a"])], Box::new(|_| {}))
        .unwrap_err();
    assert_eq!(err, RootError::DuplicateMenuEntry("a".to_owned()));
    assert_eq!(fake.menus().len(), 0);
}

#[test]
fn the_before_build_hook_gets_the_root() {
    let (fake, root) = root();
    assert!(!fake.build_again(), "no hook yet");
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&titles);
    root.set_before_build(Arc::new(move |r| seen.lock().unwrap().push(r.title())));
    assert!(fake.build_again());
    assert_eq!(*titles.lock().unwrap(), ["T"]);
}

//! `AppWidget` is a `HostedRoot`: status, menus, quit, select and the before-build hook behave through `Arc<dyn HostedRoot>`.
//!
//! Tests: Adapter tests – the same calls as the widget's own methods, made through the neutral contract.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use blinc_layout::div::div;
use fs_components_app::{AppWidget, BlincRoots, Element, Screen, Surface};
use fs_components_form::hosted_menu::{Menu, MenuEntry};
use fs_components_form::hosted_root::{HostedRoot, RootError, RootId};
use fs_components_form::privacy::Privacy;
use fs_components_form::status::Status;

struct Plain;

impl Surface for Plain {
    fn build(&self, _w: f32, _h: f32) -> Box<dyn Element> {
        Box::new(div())
    }
}

fn root() -> (BlincRoots, Arc<dyn HostedRoot>, AppWidget) {
    let widget = AppWidget::new(
        "T",
        vec![
            Screen::new("a", "A", Arc::new(Plain)),
            Screen::new("b", "B", Arc::new(Plain)),
        ],
    )
    .unwrap();
    let roots = BlincRoots::new();
    let hosted = roots.adopt(widget.clone());
    (roots, hosted, widget)
}

#[test]
fn status_title_select_and_quit_behave_as_on_the_widget() {
    let (_, root, widget) = root();
    assert_eq!(root.title(), "T");
    assert!(root.set_title("U".to_owned()) && !root.set_title("U".to_owned()));
    assert_eq!(widget.with_shell(|s| s.title().to_owned()), "U");
    root.set_status_with(Some(Status::Info("hi".to_owned())), Privacy::Private);
    assert_eq!(root.status(), Some(Status::Info("hi".to_owned())));
    assert!(!widget.with_shell(fs_components_app::Shell::status_copyable));
    assert!(root.select("b") && !root.select("zzz"));
    assert_eq!(widget.with_shell(|s| s.current().unwrap().id.clone()), "b");
    assert!(!root.quit());
    let closed = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&closed);
    root.set_quit(Box::new(move || {
        count.fetch_add(1, Ordering::Relaxed);
    }));
    assert!(root.quit());
    assert_eq!(closed.load(Ordering::Relaxed), 1);
}

#[test]
fn menus_are_set_and_a_duplicate_is_refused_in_words() {
    let (_, root, widget) = root();
    let chosen = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&chosen);
    let menu = Menu::new("File", vec![MenuEntry::new("open", "Open")]);
    root.set_menus(
        vec![menu],
        Box::new(move |id| seen.lock().unwrap().push(id.to_owned())),
    )
    .unwrap();
    assert!(widget.choose("open"));
    assert_eq!(*chosen.lock().unwrap(), vec!["open".to_owned()]);
    let twice = Menu::new(
        "X",
        vec![MenuEntry::new("a", "A"), MenuEntry::new("a", "B")],
    );
    let refused = root.set_menus(vec![twice], Box::new(|_| {}));
    assert_eq!(refused, Err(RootError::DuplicateMenuEntry("a".to_owned())));
}

#[test]
fn a_root_of_another_engine_is_refused_in_words() {
    let (roots, root, _) = root();
    assert_eq!(
        roots
            .widget(root.id())
            .unwrap()
            .with_shell(|s| s.title().to_owned()),
        "T"
    );
    let other = BlincRoots::new();
    let why = other.widget(root.id()).err().unwrap().to_string();
    assert!(why.contains("not made by this toolkit"), "{why}");
    assert!(roots.forget(root.id()) && roots.widget(RootId(u64::MAX)).is_err());
}

#[test]
fn the_before_build_hook_gets_the_root() {
    let (_, root, widget) = root();
    let titles = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&titles);
    root.set_before_build(Arc::new(move |root| {
        seen.lock().unwrap().push(root.title());
    }));
    fs_components_render::ensure_context_state();
    let _ = widget.build(100.0, 100.0);
    assert_eq!(*titles.lock().unwrap(), vec!["T".to_owned()]);
}

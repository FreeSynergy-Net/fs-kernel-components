//! Setting the title of the program: a hook that words the title at the start of every build must not ask for the next build on every
//! build (an endless rebuild loop).
//!
//! Tests: Specification of `AppWidget::set_title`; no window is opened.

use fs_components_app::AppWidget;

#[test]
fn the_same_title_set_again_changes_nothing_and_asks_for_no_rebuild() {
    let widget = AppWidget::new("Tasks", Vec::new()).expect("a program without screens");
    assert!(
        !widget.set_title("Tasks"),
        "the title is the same: no change"
    );
    assert!(widget.set_title("Aufgaben"), "a new title is a change");
    assert!(!widget.set_title("Aufgaben"), "the same again: no change");
    assert!(widget.set_title("Tasks"), "and back");
}

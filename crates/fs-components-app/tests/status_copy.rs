//! The copy zone of the status line and of the panel with the whole text: the whole message goes to the clipboard port, a private
//! message is never offered, and a clipboard that refuses is said. No real clipboard is touched.
//!
//! Tests: Test fixture over the harness of the menus.

#[path = "menu_common/mod.rs"]
mod menu_common;

use std::sync::{Arc, Mutex};

use fs_components_app::SharedClipboard;
use fs_components_commands::{Clip, ClipRefused, Clipboard, NoClipboard};
use fs_components_form::privacy::Privacy;
use fs_components_form::status::Status;
use menu_common::Harness;
use menu_common::fixture::harness;

const LINE: &str = "fs-app-status";
const ZONE: &str = "fs-app-status-copy";
const PANEL: &str = "fs-app-status-panel";
const PANEL_ZONE: &str = "fs-app-status-panel-copy";

#[derive(Default)]
struct Kept(Mutex<Vec<String>>);

struct Port(Arc<Kept>);

impl Clipboard for Port {
    fn put(&self, clip: &Clip) -> Result<(), ClipRefused> {
        self.0.0.lock().unwrap().push(clip.text()?.to_owned());
        Ok(())
    }
    fn take(&self) -> Result<Clip, ClipRefused> {
        Err(ClipRefused::Empty)
    }
}

fn with(status: Status, clipboard: SharedClipboard) -> Harness {
    with_privacy(status, Privacy::Open, clipboard)
}

fn with_privacy(status: Status, privacy: Privacy, clipboard: SharedClipboard) -> Harness {
    let (mut h, _, _) = harness(&["a"]);
    h.app.set_clipboard(clipboard);
    h.app.set_status_with(Some(status), privacy);
    h.rebuild();
    h.frame();
    h
}

fn kept() -> (Arc<Kept>, SharedClipboard) {
    let kept = Arc::new(Kept::default());
    (Arc::clone(&kept), Arc::new(Port(kept)))
}

/// Press near the right end of the status line, where the copy zone is.
fn press_zone(h: &mut Harness) {
    let (x, y, w, height) = h.bounds(LINE);
    h.press_at((x + w - 8.0, y + height / 2.0));
    h.frame();
}

fn long() -> String {
    format!(
        "{}failed: the last words",
        "Imported 3, 0 already known. ".repeat(12)
    )
}

#[test]
fn a_press_on_the_copy_zone_puts_the_whole_message_on_the_clipboard_also_when_the_line_cuts_it() {
    let (kept, port) = kept();
    let text = long();
    let mut h = with(Status::Problem(text.clone()), port);
    assert!(h.has(ZONE));
    press_zone(&mut h);
    assert_eq!(*kept.0.lock().unwrap(), [text]);
    assert!(!h.has(PANEL), "a press on the zone does not open the panel");
}

#[test]
fn an_info_message_is_copied_as_it_is_worded() {
    let (kept, port) = kept();
    let mut h = with(Status::Info("Saved.".to_owned()), port);
    press_zone(&mut h);
    assert_eq!(*kept.0.lock().unwrap(), ["Saved."]);
}

#[test]
fn a_private_message_has_no_copy_zone_and_nothing_reaches_the_clipboard() {
    let (kept, port) = kept();
    let mut h = with_privacy(
        Status::Info("the token is abc".to_owned()),
        Privacy::Private,
        port,
    );
    assert!(!h.has(ZONE));
    press_zone(&mut h);
    assert!(kept.0.lock().unwrap().is_empty());
    assert_eq!(h.app.copy_status(), Err(ClipRefused::NothingSelected));
    assert!(kept.0.lock().unwrap().is_empty());
}

#[test]
fn no_message_no_zone() {
    let (_, port) = kept();
    let h = with(Status::Info(String::new()), port);
    assert!(!h.has(ZONE));
}

#[test]
fn the_panel_with_the_whole_text_has_its_own_copy_symbol() {
    let (kept, port) = kept();
    let text = long();
    let mut h = with(Status::Problem(text.clone()), port);
    h.click(LINE);
    assert!(h.has(PANEL) && h.has(PANEL_ZONE));
    h.click(PANEL_ZONE);
    assert_eq!(*kept.0.lock().unwrap(), [text]);
    assert!(h.has(PANEL), "the panel stays open");
}

#[test]
fn the_panel_of_a_private_message_has_no_copy_symbol() {
    let (_, port) = kept();
    let mut h = with_privacy(Status::Problem(long()), Privacy::Private, port);
    h.click(LINE);
    assert!(h.has(PANEL));
    assert!(!h.has(PANEL_ZONE));
}

#[test]
fn a_clipboard_that_refuses_is_said_never_silent() {
    let mut h = with(Status::Info("Saved.".to_owned()), Arc::new(NoClipboard));
    press_zone(&mut h);
    h.settle();
    let said = h.app.with_shell(|s| s.status().cloned());
    assert_eq!(
        said,
        Some(Status::Problem("Nothing could be copied.".to_owned()))
    );
}

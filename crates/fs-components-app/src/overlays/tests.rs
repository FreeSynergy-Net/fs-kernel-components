//! Tests of `BlincOverlays` (a child module: it sees the private parts it checks).
//!
//! Pattern: Facade (one named call over the test setup of `BlincOverlays`, a child module so it sees the private parts it checks).

use fs_components_form::form_write::WriteRefused;
use fs_components_form::menu::Asks;

use super::*;

fn overlays() -> BlincOverlays {
    BlincOverlays::new(Arc::new(|key: &str| match key {
        "menu.refused.not-yours" => "Only the owner may delete".to_owned(),
        other => other.to_owned(),
    }))
}

#[test]
fn a_line_that_asks_for_fields_ends_in_an_ellipsis_and_a_plain_one_does_not() {
    let mut edit = MenuLine::plain("task.edit".to_owned());
    edit.label = "Edit".to_owned();
    let edit = edit.asking(Asks::Fields);
    let mut done = MenuLine::plain("task.done".to_owned());
    done.label = "Mark done".to_owned();
    assert_eq!(overlays().entry(&edit).label, "Edit\u{2026}");
    assert_eq!(overlays().entry(&done).label, "Mark done");
}

#[test]
fn the_reason_of_a_locked_line_is_the_said_sentence_not_the_code() {
    let line = MenuLine::plain("task.delete".to_owned()).locked(WriteRefused::new("not-yours"));
    let entry = overlays().entry(&line);
    assert!(entry.disabled);
    assert_eq!(entry.reason.as_deref(), Some("Only the owner may delete"));
    // a code the host's words do not know is said as the code (never empty)
    let unknown = MenuLine::plain("x".to_owned()).locked(WriteRefused::new("odd"));
    assert_eq!(overlays().entry(&unknown).reason.as_deref(), Some("odd"));
}

#[test]
fn ask_without_dialogs_is_said_and_answered_not_silent() {
    let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = cancelled.clone();
    let req = AskRequest {
        origin: "row-1".to_owned(),
        ask: fs_components_form::ask::CommandAsk {
            title: "Edit".to_owned(),
            items: Vec::new(),
            confirm: None,
        },
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(move || flag.store(true, std::sync::atomic::Ordering::SeqCst)),
    };
    let o = overlays();
    assert_eq!(o.toast_count(), 0);
    o.ask(req);
    assert_eq!(o.toast_count(), 1, "an error toast is shown");
    assert!(
        cancelled.load(std::sync::atomic::Ordering::SeqCst),
        "the asker is answered"
    );
}

/// A clipboard that keeps what was put, so no test touches the real one.
#[derive(Default)]
struct Kept(Mutex<Vec<String>>);

impl fs_components_commands::Clipboard for Kept {
    fn put(
        &self,
        clip: &fs_components_commands::Clip,
    ) -> Result<(), fs_components_commands::ClipRefused> {
        self.0.lock().unwrap().push(clip.text()?.to_owned());
        Ok(())
    }
    fn take(&self) -> Result<fs_components_commands::Clip, fs_components_commands::ClipRefused> {
        Err(fs_components_commands::ClipRefused::Empty)
    }
}

/// A shared clipboard that several clones of a test can read.
struct Shared(Arc<Kept>);

impl fs_components_commands::Clipboard for Shared {
    fn put(
        &self,
        clip: &fs_components_commands::Clip,
    ) -> Result<(), fs_components_commands::ClipRefused> {
        self.0.put(clip)
    }
    fn take(&self) -> Result<fs_components_commands::Clip, fs_components_commands::ClipRefused> {
        self.0.take()
    }
}

#[test]
fn the_copy_line_of_an_error_toast_puts_exactly_its_text_on_the_clipboard() {
    let kept = Arc::new(Kept::default());
    let o = overlays().with_clipboard(Arc::new(Shared(Arc::clone(&kept))));
    let id = o.show_toast(Severity::Error, "Import failed: line 3", false);
    assert!(o.toasts.run_action(id), "the toast has a line");
    assert_eq!(*kept.0.lock().unwrap(), ["Import failed: line 3"]);
}

#[test]
fn a_toast_that_is_neither_warning_nor_error_and_a_window_without_clipboard_offer_no_copy_line() {
    let kept = Arc::new(Kept::default());
    let o = overlays().with_clipboard(Arc::new(Shared(Arc::clone(&kept))));
    let id = o.show_toast(Severity::Ok, "Saved", false);
    assert!(!o.toasts.run_action(id));
    let bare = overlays();
    let id = bare.show_toast(Severity::Error, "Failed", false);
    assert!(!bare.toasts.run_action(id), "no clipboard, no line");
    assert!(kept.0.lock().unwrap().is_empty());
}

/// A clipboard that refuses every copy.
struct Refusing;

impl fs_components_commands::Clipboard for Refusing {
    fn put(
        &self,
        _clip: &fs_components_commands::Clip,
    ) -> Result<(), fs_components_commands::ClipRefused> {
        Err(fs_components_commands::ClipRefused::NoClipboard)
    }
    fn take(&self) -> Result<fs_components_commands::Clip, fs_components_commands::ClipRefused> {
        Err(fs_components_commands::ClipRefused::Empty)
    }
}

#[test]
fn a_refused_copy_is_said_once_as_a_toast_without_a_copy_line() {
    let o = overlays().with_clipboard(Arc::new(Refusing));
    let id = o.show_toast(Severity::Error, "Import failed: line 3", false);
    assert_eq!(o.toast_count(), 1);
    assert!(o.toasts.run_action(id));
    assert_eq!(
        o.toast_count(),
        1,
        "the copy toast is gone, the refusal stands in its place"
    );
    assert!(
        !o.toasts.run_action(id + 1),
        "the saying has no copy line, so it cannot say itself again"
    );
    assert_eq!(o.toast_count(), 1);
}

#[test]
fn the_words_of_a_refused_copy_are_the_text_of_the_shell_in_the_window_language_or_english() {
    assert_eq!(overlays().refused_copy_words(), "Nothing could be copied.");
    let german = BlincOverlays::new(Arc::new(|key: &str| match key {
        "shell-copy-refused" => "Es konnte nichts kopiert werden.".to_owned(),
        other => other.to_owned(),
    }));
    assert_eq!(
        german.refused_copy_words(),
        "Es konnte nichts kopiert werden."
    );
}

#[test]
fn a_refusal_after_the_overlay_closed_by_itself_opens_the_overlay_again() {
    let o = overlays().with_clipboard(Arc::new(Refusing));
    let id = o.show_toast(Severity::Error, "Import failed: line 3", false);
    // The overlay of the stack is gone (a handle the stack does not hold).
    *o.toast_raw.lock().unwrap() = Some(u64::MAX);
    assert!(o.toasts.run_action(id));
    assert_ne!(
        *o.toast_raw.lock().unwrap(),
        Some(u64::MAX),
        "the refusal is shown in a fresh overlay, not into a closed one"
    );
}

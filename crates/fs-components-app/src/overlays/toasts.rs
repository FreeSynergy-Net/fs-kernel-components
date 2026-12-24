//! The toasts of a window: showing one, and the copy line of a warning or an error toast (a refused copy is said, never silent).
//!
//! Pattern: Extension (a second `impl` of `BlincOverlays`, moved out of `overlays.rs` for its size; the toast stack stays in the one struct).

use blinc_layout::div::div;
use blinc_layout::overlay_state::overlay_stack;
use blinc_layout::widgets::overlay::Corner;
use blinc_layout::widgets::overlay_stack::{OverlayBuilder, OverlayHandle};
use fs_components_form::form_view::said_or;
use fs_components_widgets::states::Severity;
use fs_components_widgets::toast::{Toast, Toasts};
use fs_components_words::Words;

use std::sync::{Arc, Mutex, PoisonError};

use super::{BlincOverlays, TOAST_HOLD_MS, TOAST_MS};

impl BlincOverlays {
    /// The toast stack of this window, for a test to look at.
    #[cfg(test)]
    pub(super) fn toast_count(&self) -> usize {
        self.toasts.count()
    }

    /// The words that say a copy did not happen: the text `shell-copy-refused` of the shell (also the status line's), through the
    /// window's `say`; a host that does not know it gets the English words of the shell.
    pub(super) fn refused_copy_words(&self) -> String {
        let key = crate::message_copy::COPY_REFUSED_TEXT;
        let said = (self.say)(key);
        if said != key {
            return said;
        }
        crate::texts::shell_texts(&fs_components_words::Locale::english())
            .say(
                &fs_components_words::TextId::new(key),
                &fs_components_words::Args::new(),
            )
            .text()
            .to_owned()
    }

    pub(super) fn show_toast(&self, severity: Severity, text: &str, undo: bool) -> u64 {
        let mut toast = Toast::new(severity, text).lasts(TOAST_MS);
        if let (true, Some(run)) = (undo, self.undo.clone()) {
            let key = "toast.undo";
            toast = toast.action(&said_or((self.say)(key), key, "Undo"), move || run());
        } else if let (true, Some(clipboard)) = (
            matches!(severity, Severity::Warn | Severity::Error),
            self.clipboard.clone(),
        ) {
            // A message a person may want to keep (to report it, to search for it): one line puts the whole text on the clipboard.
            let key = "common.copy";
            let words = text.to_owned();
            // A refused copy is said once, as a toast of its own (it has no copy line, so it cannot repeat itself).
            let refused = self.refused_copy_words();
            let stack = self.toasts.clone();
            let raw = Arc::clone(&self.toast_raw);
            toast = toast.action(&said_or((self.say)(key), key, "Copy"), move || {
                if clipboard
                    .put(&fs_components_commands::Clip::plain(words.as_str()))
                    .is_err()
                {
                    stack.push(Toast::new(Severity::Error, &refused).lasts(TOAST_MS));
                    // The overlay may have closed on its own meanwhile: the saying opens it again, the same step as any toast.
                    keep_open(&stack, &raw);
                }
            });
        }
        let id = self.toasts.push(toast);
        keep_open(&self.toasts, &self.toast_raw);
        id
    }
}

/// The overlay of the toast stack is open: when it is not (never shown, or closed by itself), it is shown now.
fn keep_open(toasts: &Toasts, raw: &Mutex<Option<u64>>) {
    let mut raw = raw.lock().unwrap_or_else(PoisonError::into_inner);
    if raw.is_none_or(|r| {
        !overlay_stack()
            .lock()
            .is_ok_and(|s| s.contains(OverlayHandle::from_raw(r)))
    }) {
        let toasts = toasts.clone();
        *raw = Some(
            OverlayBuilder::toast()
                .corner(Corner::BottomRight)
                .auto_dismiss_after_ms(TOAST_HOLD_MS)
                .content(move || div().child(toasts.build()))
                .show()
                .raw(),
        );
    }
}

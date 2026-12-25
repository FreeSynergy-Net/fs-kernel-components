//! The words of a message (status line, panel of the whole status) on the clipboard: the standard command `app.copy` run on a
//! surface that holds ONE message, read only.
//!
//! Pattern: Adapter (a [`Status`] to the port [`ClipSurface`] of `fs-components-commands`), run by the same [`EditCommand::Copy`]
//! as every other copy, so there is one implementation. A person who presses the copy zone of the status line is the person the
//! command waits for; nothing else calls it. What leaves is the plain text as the program said it in the active language, whole
//! (also what the line cuts with an ellipsis). A message whose [`Privacy`] is private is never offered and never copied. The toolkit has no
//! read-only selectable text (`text_area` has only `disabled`), so selecting by dragging waits for that (see `CHECKLIST.md`).

use fs_components_commands::{Clip, ClipRefused, ClipSurface, Clipboard, EditCommand};

use fs_kernel_words::{Locale, Words};

use crate::view::OnCopy;
use crate::widget::{AppWidget, SharedClipboard, locked};
use fs_components_form::privacy::Privacy;
use fs_components_form::shell::shell_texts;
use fs_components_form::status::Status;
use std::sync::{Arc, PoisonError};

/// How wide the copy zone at the right end of the status line is, in pixels (the symbol and room to press it).
pub(crate) const COPY_ZONE: f32 = 28.0;
/// The size of the symbol in it, in pixels.
pub(crate) const COPY_SYMBOL: f32 = 14.0;
/// The freedesktop name of the symbol.
pub(crate) const COPY_ICON: &str = "edit-copy";
/// The element id of the copy zone.
pub(crate) const COPY_ID: &str = "fs-app-status-copy";
/// The id of the text of the copy zone (its tooltip and its name for assistive technology) in the texts of the shell.
pub(crate) const COPY_TEXT: &str = "shell-copy";
/// The id of the text that says the copy did not happen.
pub(crate) const COPY_REFUSED_TEXT: &str = "shell-copy-refused";

/// Whether a press at `local_x` on a line `width` wide is in the copy zone.
pub(crate) fn in_copy_zone(local_x: f32, width: f32) -> bool {
    local_x >= width - COPY_ZONE
}

/// One message as a surface: its whole text is the selection; it cannot be changed.
pub(crate) struct MessageSurface<'a>(&'a Status, Privacy);

impl<'a> MessageSurface<'a> {
    /// The surface of `status`.
    pub(crate) fn of(status: &'a Status, privacy: Privacy) -> Self {
        Self(status, privacy)
    }
}

impl ClipSurface for MessageSurface<'_> {
    fn copy(&self) -> Result<Clip, ClipRefused> {
        if self.1.allows_copy() && self.0.has_words() {
            Ok(Clip::plain(self.0.text()))
        } else {
            Err(ClipRefused::NothingSelected)
        }
    }
    fn can_change(&self) -> Result<(), ClipRefused> {
        Err(ClipRefused::ReadOnly)
    }
    fn remove_selection(&mut self) -> Result<(), ClipRefused> {
        Err(ClipRefused::ReadOnly)
    }
    fn paste(&mut self, _clip: Clip) -> Result<(), ClipRefused> {
        Err(ClipRefused::ReadOnly)
    }
    fn select_all(&mut self) -> Result<(), ClipRefused> {
        Ok(())
    }
}

/// Run `app.copy` for a person on `status`.
///
/// # Errors
/// The refusal of the surface (a private or empty message) or of the clipboard.
pub(crate) fn copy_of(
    status: &Status,
    privacy: Privacy,
    clipboard: &dyn Clipboard,
) -> Result<(), ClipRefused> {
    EditCommand::Copy.run(&mut MessageSurface::of(status, privacy), clipboard)
}

impl AppWidget {
    /// Where the copy of a message of the status line goes. A window a person works in has the system clipboard from the start; a
    /// picture, a played input, a run or a bot gets `NoClipboard` here (the copy zone is then drawn, and says it did not work).
    pub fn set_clipboard(&self, clipboard: SharedClipboard) {
        *self
            .clipboard
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = clipboard;
    }

    /// Copy the whole text of the status line to the clipboard, for a person who asked (the copy zone, or a menu line). A message
    /// that is private, or none at all, is refused.
    ///
    /// # Errors
    /// The refusal of the message or of the clipboard.
    pub fn copy_status(&self) -> Result<(), ClipRefused> {
        let (status, privacy) = {
            let shell = locked(&self.shell);
            (shell.status().cloned(), shell.status_privacy())
        };
        let clipboard = Arc::clone(
            &self
                .clipboard
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        match status {
            Some(status) => copy_of(&status, privacy, clipboard.as_ref()),
            None => Err(ClipRefused::NothingSelected),
        }
    }

    /// What a press on the copy zone does: copy, and say so when it did not work (never silent).
    pub(crate) fn on_copy(&self) -> OnCopy {
        let this = self.clone();
        Arc::new(move || {
            if this.copy_status().is_err() {
                let message = shell_texts(&this.locale()).say(
                    &fs_kernel_words::TextId::new(COPY_REFUSED_TEXT),
                    &fs_kernel_words::Args::new(),
                );
                this.set_status(Some(Status::Problem(message.text().to_owned())));
            }
        })
    }

    /// The language the shell's own words are in.
    fn locale(&self) -> Locale {
        self.with_standard(|s| s.locale.clone())
            .unwrap_or_else(Locale::english)
    }

    /// The name of the copy zone (its tooltip), in the language of the shell.
    pub(crate) fn copy_label(&self) -> String {
        shell_texts(&self.locale())
            .say(
                &fs_kernel_words::TextId::new(COPY_TEXT),
                &fs_kernel_words::Args::new(),
            )
            .text()
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_message_is_the_selection_and_it_cannot_be_changed() {
        let status = Status::Problem("Import failed: line 3".to_owned());
        let mut surface = MessageSurface::of(&status, Privacy::Open);
        surface.select_all().unwrap();
        assert_eq!(
            surface.copy().unwrap().text().unwrap(),
            "Import failed: line 3"
        );
        assert_eq!(surface.can_change(), Err(ClipRefused::ReadOnly));
        assert_eq!(surface.remove_selection(), Err(ClipRefused::ReadOnly));
        assert_eq!(surface.paste(Clip::plain("x")), Err(ClipRefused::ReadOnly));
    }

    #[test]
    fn a_private_or_empty_message_has_nothing_to_copy() {
        for (status, privacy) in [
            (Status::Info("secret words".to_owned()), Privacy::Private),
            (
                Status::Problem("secret problem".to_owned()),
                Privacy::Private,
            ),
            (Status::Info(String::new()), Privacy::Open),
        ] {
            assert_eq!(
                MessageSurface::of(&status, privacy).copy().unwrap_err(),
                ClipRefused::NothingSelected
            );
        }
    }

    #[test]
    fn the_zone_is_the_right_end_of_the_line() {
        assert!(in_copy_zone(790.0, 800.0));
        assert!(!in_copy_zone(400.0, 800.0));
    }
}

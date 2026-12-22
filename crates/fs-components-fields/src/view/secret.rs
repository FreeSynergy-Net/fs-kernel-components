//! The entry of a secret: masked, one line, the typed text goes ONLY out through [`SecretInput::take`].
//!
//! Pattern: Adapter over Blinc's `text_input` (type `Password`, masked) + Memento-free hand-over: the component keeps no text of its own
//! (no parts, no `join`, no `on_change(&str)`): the one place the text exists is the toolkit's entry, until `take` moves it out as a
//! [`Secret`] and wipes the entry. A change tells only THAT something changed (no text), so nothing that listens can read it.
//!
//! What the toolkit does not let us close (told to the reviewers, see the checklist): its entry keeps the text in its own state and in
//! its own undo history while typing, and it writes the selection to the system clipboard on Primary+C/X. This entry therefore drops
//! the selection on every key and every pointer event (press, move, drag, release), cancels the touch long-press and hides the edit menu (nothing is selected when a copy comes) and tells the reader why (`secret.no-copy`);
//! `take` wipes the value and pushes the undo history out with empty entries.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::div;
use blinc_layout::widgets::text_edit::hide_edit_menu;
use blinc_layout::widgets::text_input::{
    SharedTextInputData, cancel_long_press_timer, refresh_text_input, text_input,
};
use fs_components_primitives::{FieldData, with_field_font};
use fs_components_widgets::Element;
use fs_components_widgets::live::Live;
use fs_kernel_types::Secret;
use zeroize::Zeroize;

use super::{Look, Say};
use crate::keyboard::KeyboardKind;

/// How many empty entries push the history of the toolkit's entry out (its history holds at most 100).
const HISTORY: usize = 101;

/// The key codes of the window (as `fs-components-app`'s `key_events` reads them): C and X, which copy and cut with the primary key.
const KEY_C: u32 = 67;
const KEY_X: u32 = 88;

/// Told after a key or a click that something changed (never what).
pub type OnTyped = Arc<dyn Fn() + Send + Sync>;

struct Inner {
    data: SharedTextInputData,
    /// Gives the signals of `data` back when the entry is gone.
    _keep: FieldData,
    look: Look,
    say: Arc<dyn Say>,
    name: Option<String>,
    on_typed: Option<OnTyped>,
    live: Live,
    /// A copy was asked for and refused: the sentence stands under the entry.
    told: Mutex<bool>,
}

/// The entry of a secret. Make it once per field and keep it; `build` gives the element each time the form is drawn.
#[derive(Clone)]
pub struct SecretInput {
    inner: Arc<Inner>,
}

impl SecretInput {
    /// An empty entry; the parts of its element get the id `name` (for tests and automation); `on_typed` is told that the text changed.
    pub fn new(
        look: Look,
        say: Arc<dyn Say>,
        name: Option<&str>,
        on_typed: Option<OnTyped>,
    ) -> Self {
        let keep = FieldData::new();
        Self {
            inner: Arc::new(Inner {
                data: keep.text_input(),
                _keep: keep,
                look,
                say,
                name: name.map(str::to_owned),
                on_typed,
                live: Live::new(),
                told: Mutex::new(false),
            }),
        }
    }

    /// Nothing is typed.
    pub fn is_blank(&self) -> bool {
        self.inner.lock().value.is_empty()
    }

    /// Move the typed text out and wipe the entry; `None` when nothing is typed. The one way the text leaves.
    pub fn take(&self) -> Option<Secret<String>> {
        let mut d = self.inner.lock();
        if d.value.is_empty() {
            return None;
        }
        let typed = Secret::new(std::mem::take(&mut d.value));
        d.value.zeroize();
        d.cursor = 0;
        d.selection_start = None;
        for _ in 0..HISTORY {
            d.insert("");
        }
        drop(d);
        refresh_text_input(&self.inner.data);
        Some(typed)
    }

    /// Drop what a copy or cut would take: nothing stays selected (the toolkit acts on a key BEFORE this runs, so a selection is
    /// dropped by the key or release that made it, and a copy or cut that follows finds none). A copy or cut key is told to the reader.
    fn guard(inner: &Arc<Inner>, copy_key: bool) {
        inner.lock().selection_start = None;
        if copy_key {
            *inner.told.lock().unwrap_or_else(PoisonError::into_inner) = true;
            inner.live.refresh();
        }
    }

    /// A press, a move or a drag on the entry: nothing stays selected (a Primary+C or +X during a held mouse drag finds nothing), the
    /// touch long-press that would show the edit menu (Cut, Copy) is cancelled, and an edit menu already shown is hidden.
    fn pointer(inner: &Arc<Inner>) {
        inner.lock().selection_start = None;
        cancel_long_press_timer();
        hide_edit_menu();
    }

    /// The element to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let inner = &self.inner;
        let look = inner.look;
        let (s, pal) = (look.style, look.palette());
        let typed = inner.on_typed.clone();
        let mut entry = with_field_font(text_input(&inner.data))
            .input_type(super::keyboard::input_type(KeyboardKind::Password))
            .masked(true)
            .h(s.heights.control)
            .text_size(s.text.body)
            .rounded(s.radii.control)
            .border(1.0, Look::color(pal.border))
            .idle_bg_color(Look::color(pal.field))
            .text_color(Look::color(pal.text))
            .cursor_color(Look::color(pal.accent_text))
            .selection_color(Look::color(pal.selected))
            .w_full()
            .on_change(move |_text: &str| {
                if let Some(typed) = &typed {
                    typed();
                }
            });
        if let Some(name) = &inner.name {
            entry = entry.id(name);
        }
        let on = Arc::clone(inner);
        let (up, key) = (Arc::clone(inner), Arc::clone(inner));
        let (down, over, drag) = (Arc::clone(inner), Arc::clone(inner), Arc::clone(inner));
        let guarded = div()
            .w_full()
            .on_mouse_down(move |_| Self::pointer(&down))
            .on_mouse_move(move |_| Self::pointer(&over))
            .on_drag(move |_| Self::pointer(&drag))
            .on_mouse_up(move |_| {
                Self::guard(&up, false);
                Self::pointer(&up);
            })
            .on_key_down(move |ctx| {
                Self::guard(
                    &key,
                    (ctx.ctrl || ctx.meta) && matches!(ctx.key_code, KEY_C | KEY_X),
                );
            })
            .child(entry);
        div()
            .class("fs-field-input")
            .flex_col()
            .gap_px(s.spacing.xs)
            .w_full()
            .child(guarded)
            .child(inner.live.region("hint", move || {
                let told = *on.told.lock().unwrap_or_else(PoisonError::into_inner);
                let (look, mut column) = (on.look, div().flex_col());
                if told {
                    column = column.child(look.text(
                        on.say.say("secret.no-copy"),
                        look.style.text.caption,
                        look.palette().text_weak,
                    ));
                }
                column
            }))
    }
}

impl Inner {
    fn lock(&self) -> std::sync::MutexGuard<'_, blinc_layout::widgets::text_input::TextInputData> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

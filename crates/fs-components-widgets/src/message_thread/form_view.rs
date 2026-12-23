//! The block `message-thread` as a [`FormView`] of the form `rows@^1.0.0`: the messages of a conversation in time order, the own ones
//! on one side and the others on the other, with day lines, quotes, reactions, the delivery state and the mark of an AI author.
//! It reads only optional channels (`author`, `sent`, `body`, `body-media-type`, `in-reply-to`, `delivery`, `reactions`,
//! `unread-from`, `media`, `media-type`, `mark`), reports the choice of a message and fires the gestures `reply`, `react` and `retry`.
//! It has NO way to send: sending is a workflow behind the place (CLAUDE.md 7a.15), and the block `message-composer` owns what is typed.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`FormInput` in, [`Reading`] out); the host's [`DrawCtx::viewer`] says whose messages
//! are "own", and [`DrawCtx::contents`] is the only way to the bytes of a picture.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::NoState;
use blinc_layout::stateful::stateful;
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_core::row_commands::{ChoosingRows, RowEvents};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, Mounted};
use fs_components_form::unit_view;

use super::draw;
use super::draw_message::Cx;
use super::limits::ThreadLimits;
use super::reading::Reading;
use super::state::Interaction;
use super::words::Words;

/// The widget this view is (`widget` of the block `message-thread`).
pub const WIDGET: &str = "MessageThread";

/// The width the body of a message may take, as a share of the thread (a message is a bubble, not a full line).
const BODY_SHARE: f32 = 0.7;

unit_view! {
    /// The view of the block `message-thread`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedThread {
            held: Arc::new(Mutex::new(input)),
            ctx: Arc::new(ctx),
            act: Arc::new(Interaction::new()),
        })
    }
}

/// The rows shown, the context they are read in and what the reader opened.
struct MountedThread {
    held: Arc<Mutex<FormInput>>,
    ctx: Arc<DrawCtx>,
    act: Arc<Interaction>,
}

impl BlincMounted for MountedThread {
    fn build(&self, width: f32, height: f32) -> Div {
        let (held, ctx, act) = (
            Arc::clone(&self.held),
            Arc::clone(&self.ctx),
            Arc::clone(&self.act),
        );
        let version = self.act.version();
        // The element is built again when the reader opens something (a counter, as the surface of the rich-text component does).
        let inner = stateful::<NoState>()
            .deps([version.id()])
            .on_state(move |_| {
                let input = held.lock().unwrap_or_else(PoisonError::into_inner);
                let reading = Reading::within(&input, &ctx, &ThreadLimits::standard(), &act.now());
                let rows: Arc<dyn RowEvents> = Arc::new(ChoosingRows::in_window(&ctx));
                let cx = Cx {
                    words: Words::new(&ctx),
                    ctx: &ctx,
                    act: Arc::clone(&act),
                    rows,
                    width: (width * BODY_SHARE).max(120.0),
                };
                draw::build(&reading, &cx, width, height)
            });
        div().w(width).child(inner)
    }
}

impl Mounted for MountedThread {
    fn refresh(&self, input: FormInput) {
        let before = std::mem::replace(
            &mut *self.held.lock().unwrap_or_else(PoisonError::into_inner),
            input.clone(),
        );
        // A chosen message that left the source is taken back from the page (what `reports = ["choice"]` promises).
        ChoosingRows::in_window(&self.ctx).drop_removed(&before.rows, &input);
    }
}

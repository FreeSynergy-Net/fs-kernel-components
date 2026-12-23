//! The block `picture-view` as a [`FormView`] of the form `single-record@^1.2.0`: ONE picture in a pane, with its title, caption and
//! licence. The picture comes only from the optional channel `media` (a content reference the host resolves) and `media-type`.
//! Read only first: it accepts nothing and reports nothing.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`FormInput` in, [`Reading`] out); the host's [`DrawCtx::contents`] is the only way to
//! bytes.

use std::sync::{Mutex, PoisonError};

use blinc_layout::div::Div;
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, Mounted};
use fs_components_form::unit_view;

use super::draw;
use super::reading::Reading;
use super::words::Words;

/// The widget this view is (`widget` of the block `picture-view`).
pub const WIDGET: &str = "PictureView";

unit_view! {
    /// The view of the block `picture-view`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedPicture {
            held: Mutex::new(input),
            ctx,
        })
    }
}

/// The record shown and the context it is read in.
struct MountedPicture {
    held: Mutex<FormInput>,
    ctx: DrawCtx,
}

impl BlincMounted for MountedPicture {
    fn build(&self, width: f32, height: f32) -> Div {
        let input = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let reading = Reading::of(&input, &self.ctx);
        draw::build(&reading, &Words::new(&self.ctx), width, height)
    }
}

impl Mounted for MountedPicture {
    fn refresh(&self, input: FormInput) {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = input;
    }
}

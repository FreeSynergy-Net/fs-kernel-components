//! `picture-view`: ONE picture in a pane (the main place of a program that shows a single picture).
//!
//! Pattern: Adapter — the record of `single-record` in ([`Reading`]), Blinc layout out. The block asks the host for the bytes of the
//! reference in the channel `media` through the port [`DrawCtx::contents`](fs_components_form::form_view::DrawCtx) and never fetches
//! an address or opens a path itself. It draws the title (with the mark of the actor beside it), the picture fitted inside the stage,
//! the caption and the licence; with no picture it says so in words and draws nothing that looks like an image. Read only; zoom and
//! pan come later (card in `CHECKLIST.md`).

mod draw;
pub mod form_view;
mod limits;
mod reading;
pub(crate) mod sniff;
mod styles;
mod words;

pub use limits::{CEILING_BYTES, CEILING_PIXELS, PictureLimits};
pub use reading::{MEDIA, MEDIA_TYPE, Reading, Shown};
pub use styles::STYLES;
pub use words::{KEYS, TEXTS, pairs_missing};

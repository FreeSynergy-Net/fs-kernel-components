//! `message-thread`: the messages of a conversation in a pane, in time order.
//!
//! Pattern: Adapter — the rows of `rows` in ([`Reading`]), Blinc layout out. Whose message it is, is the viewer's (`DrawCtx::viewer`);
//! the mark of an AI author is the kind the channel `mark` carries and never a word of the body; a quote is drawn only from the rows
//! the viewer already got (a message not in the set is "missing", and the block never asks for one by id); a body is plain text,
//! markdown through the rich-text component, or refused (HTML); a link is plain text; a picture is a box until the reader asks, and
//! then only the host's content port gives it. It owns no input (the block `message-composer` does) and has no way to send.

mod body;
mod day;
mod delivery;
mod draw;
mod draw_body;
mod draw_message;
pub mod form_view;
mod limits;
mod message;
mod reading;
mod state;
mod styles;
mod words;

pub use body::{Body, Rest};
pub use delivery::Delivery;
pub use limits::{CEILING_COLLAPSED, CEILING_EXCERPT, CEILING_SHOWN, ThreadLimits};
pub use message::{Message, Picture, Quote, Reaction, Side};
pub use reading::{Item, Reading, Shown};
pub use state::{Interaction, Opened};
pub use styles::STYLES;
pub use words::{KEYS, TEXTS, pairs_missing};

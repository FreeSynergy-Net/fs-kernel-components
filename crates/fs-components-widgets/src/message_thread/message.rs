//! One message as the block draws it: everything is read from the channels of ONE row, and from the rows the viewer already got.
//!
//! Pattern: Adapter (the channels of a row in, a [`Message`] out) + Value Object. Two rules hold here and nowhere else:
//! - Whose message it is, is the VIEWER's (`DrawCtx::viewer` against the channel `author`), never a field of the message.
//! - The mark of the author is the kind the channel `mark` carries ([`Mark::of`]); the body is never read for it.
//!   A quote is drawn ONLY from the rows in the set: a message that is not in it is [`Quote::Missing`], and nothing asks for it.

use fs_components_core::actor_mark::Mark;
use fs_components_core::contents::ContentOutcome;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::DrawCtx;
use fs_kernel_types::{BasicValue, Reference};

use super::body::Body;
use super::delivery::Delivery;
use super::limits::{ThreadLimits, cut};
use super::state::Opened;
use super::words::UNKNOWN_AUTHOR;
use crate::picture_view::sniff;
use crate::picture_view::{PictureLimits, Shown};

/// The channel of the author (an Actor reference; its name is drawn, never its id).
pub const AUTHOR: &str = "author";
/// The channel of the moment the message was sent (RFC 3339).
pub const SENT: &str = "sent";
/// The channel of the text.
pub const BODY: &str = "body";
/// The channel of the media type of the text (`text/plain`, `text/markdown`; none = plain).
pub const BODY_MEDIA_TYPE: &str = "body-media-type";
/// The channel of the message this one answers (the key of that message).
pub const IN_REPLY_TO: &str = "in-reply-to";
/// The channel of the delivery state (`sent`, `delivered`, `failed`).
pub const DELIVERY: &str = "delivery";
/// The channel of the reactions: one value per reaction given, equal values are counted.
pub const REACTIONS: &str = "reactions";
/// The channel that names the first unread message (its key); any row may carry it.
pub const UNREAD_FROM: &str = "unread-from";
/// The channel of a picture (a content reference the host resolves) and its media type.
pub const MEDIA: &str = "media";
/// The media type of the picture.
pub const MEDIA_TYPE: &str = "media-type";

/// Whose message it is, from where the reader stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Written by the viewer.
    Own,
    /// Written by anybody else (also when there is no viewer).
    Other,
}

/// The line that quotes the message this one answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quote {
    /// An answer to nothing.
    None,
    /// The message is in the set: its author and the start of its text.
    Of {
        /// The name of the author.
        author: String,
        /// The start of the text (empty when the quoted body is not drawn).
        excerpt: String,
    },
    /// The message is not in the set (not loaded, or not visible to the viewer): said so, and never asked for.
    Missing,
}

/// A reaction and how many gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    /// The reaction as the data gives it.
    pub sign: String,
    /// How many gave it.
    pub count: usize,
}

/// A picture of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picture {
    /// Not asked for yet: a box with a word and nothing loaded.
    Closed,
    /// Asked for: what the host's content port gave (by reference, never by address).
    Open(Shown),
}

/// One message.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    /// The key of the row.
    pub key: String,
    /// Whose it is.
    pub side: Side,
    /// The name of the author.
    pub author: String,
    /// The mark of the author's kind.
    pub mark: Option<Mark>,
    /// The body.
    pub body: Body,
    /// The quote.
    pub quote: Quote,
    /// The reactions, in the order they first appear.
    pub reactions: Vec<Reaction>,
    /// The delivery state.
    pub delivery: Option<Delivery>,
    /// The picture, when the row has one.
    pub picture: Option<Picture>,
}

/// The name of the author of `row` as the host draws it; a word when there is none.
fn author_name(row: &FormRow, ctx: &DrawCtx) -> String {
    row.first_shown(AUTHOR, &*ctx.say).map_or_else(
        || super::words::Words::new(ctx).say(UNKNOWN_AUTHOR),
        fs_components_core::referent::ShownText::into_string,
    )
}

impl Message {
    /// The message of `row`; `input` is the set the viewer got (a quote is looked for there and nowhere else).
    pub fn of(
        row: &FormRow,
        input: &FormInput,
        ctx: &DrawCtx,
        limits: &ThreadLimits,
        opened: &Opened,
    ) -> Self {
        let own = ctx
            .viewer
            .as_ref()
            .zip(row.get(AUTHOR))
            .is_some_and(|(viewer, author)| viewer.is(author));
        Self {
            key: row.key.clone(),
            side: if own { Side::Own } else { Side::Other },
            author: author_name(row, ctx),
            mark: Mark::of(row, ctx),
            body: Self::body(row, limits, opened.expanded.contains(&row.key)),
            quote: Self::quote(row, input, ctx, limits),
            reactions: Self::reactions(row),
            delivery: row.get(DELIVERY).and_then(Delivery::parse),
            picture: Self::picture(row, ctx, opened),
        }
    }

    fn body(row: &FormRow, limits: &ThreadLimits, expanded: bool) -> Body {
        Body::of(
            row.plain(BODY).unwrap_or_default(),
            row.plain(BODY_MEDIA_TYPE).unwrap_or_default(),
            limits,
            expanded,
        )
    }

    /// The quote of `row`: found only among the rows of `input`.
    fn quote(row: &FormRow, input: &FormInput, ctx: &DrawCtx, limits: &ThreadLimits) -> Quote {
        let Some(target) = row.get(IN_REPLY_TO) else {
            return Quote::None;
        };
        let Some(quoted) = input.rows.iter().find(|r| r.key == target) else {
            return Quote::Missing;
        };
        let body = Self::body(quoted, limits, false);
        let line = body.plain().lines().next().unwrap_or_default();
        let (excerpt, more) = cut(line, limits.excerpt());
        Quote::Of {
            author: author_name(quoted, ctx),
            excerpt: if more {
                format!("{excerpt}\u{2026}")
            } else {
                excerpt.to_owned()
            },
        }
    }

    fn reactions(row: &FormRow) -> Vec<Reaction> {
        let mut out: Vec<Reaction> = Vec::new();
        for sign in row.all(REACTIONS).into_iter().filter(|s| !s.is_empty()) {
            match out.iter_mut().find(|r| r.sign == sign) {
                Some(r) => r.count += 1,
                None => out.push(Reaction {
                    sign: sign.to_owned(),
                    count: 1,
                }),
            }
        }
        out
    }

    /// The picture of `row`: a closed box until the reader asked for it; then, and only then, the host's content port is asked, by
    /// the reference of the channel `media`.
    fn picture(row: &FormRow, ctx: &DrawCtx, opened: &Opened) -> Option<Picture> {
        let reference = row.get(MEDIA)?;
        if !opened.pictures.contains(&row.key) {
            return Some(Picture::Closed);
        }
        let Ok(reference) = Reference::parse(reference) else {
            return Some(Picture::Open(Shown::Unavailable));
        };
        let shown = match ctx.contents.content(&reference) {
            ContentOutcome::Bytes(bytes) => sniff::shown(
                &bytes,
                row.get(MEDIA_TYPE).unwrap_or_default(),
                &PictureLimits::standard(),
            ),
            ContentOutcome::Missing => Shown::Missing,
            ContentOutcome::Refused => Shown::Refused,
            ContentOutcome::TooLarge => Shown::TooLarge,
            _ => Shown::Unavailable,
        };
        Some(Picture::Open(shown))
    }
}

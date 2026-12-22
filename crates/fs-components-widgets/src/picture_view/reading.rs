//! What the block reads from one record of `single-record`: the title, the caption, the licence, the mark and the picture.
//!
//! Pattern: Adapter (the channels of the row in, a [`Reading`] out) with a small State ([`Shown`]): the picture comes ONLY from the
//! channel `media` (a content reference) and `media-type`; the bytes come from the host's accessor ([`DrawCtx::contents`]). The
//! block reads no module field and never fetches an address itself.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use fs_components_core::actor_mark::Mark;
use fs_components_core::contents::ContentOutcome;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::DrawCtx;
use fs_components_core::states::Load;
use fs_types::{BasicValue, Reference};

/// The channel that holds the content reference of the picture.
pub const MEDIA: &str = "media";
/// The channel that holds its media type (`image/png`).
pub const MEDIA_TYPE: &str = "media-type";
/// The channel of the caption.
const DESCRIPTION: &str = "description";
/// The channel of the licence; the generic `fields` may carry the same word as a path.
const LICENCE: &str = "licence";
/// The generic channel of the fields of a record.
const FIELDS: &str = "fields";

/// What the block shows in the place of the picture (and so which state it is in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// The source is still being read.
    Busy,
    /// No picture is bound: the empty-state word, no placeholder.
    Nothing,
    /// A reference is bound but the host knows no content for it.
    Missing,
    /// The host does not hand the content out (it says no reason, and neither does the block).
    Refused,
    /// The content is too big (the host says so, or the bytes or the pixels pass the limits of the block).
    TooLarge,
    /// The host has no content accessor, or the channel `media` holds no reference.
    Unavailable,
    /// The bytes are no picture (or no media type of a picture).
    Unreadable,
    /// The picture, as a data address the toolkit's image takes.
    Picture(String),
}

/// One record as the block shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The title (channel `label`).
    pub title: String,
    /// The text that tells what the picture shows (channel `description`); read out, never drawn into the picture.
    pub caption: Option<String>,
    /// The licence, as the record gives it.
    pub licence: Option<String>,
    /// The mark of the actor that made the record.
    pub mark: Option<Mark>,
    /// The picture or the reason there is none.
    pub shown: Shown,
}

impl Reading {
    /// The reading of the first record of `input` (a form of several records shows the first).
    pub fn of(input: &FormInput, ctx: &DrawCtx) -> Self {
        let Some(row) = input.rows.first() else {
            let shown = if input.load == Load::Loading {
                Shown::Busy
            } else {
                Shown::Nothing
            };
            return Self {
                title: String::new(),
                caption: None,
                licence: None,
                mark: None,
                shown,
            };
        };
        let say = &*ctx.say;
        let text = |channel: &str| {
            row.first_shown(channel, say)
                .map(fs_components_core::referent::ShownText::into_string)
        };
        Self {
            title: row.label_in("label", say),
            caption: text(DESCRIPTION),
            licence: text(LICENCE).or_else(|| {
                row.field(FIELDS, LICENCE)
                    .first()
                    .map(|v| (*v).to_owned())
                    .filter(|v| !v.is_empty())
            }),
            mark: Mark::of(row, ctx),
            shown: Self::picture(input, row, ctx),
        }
    }

    fn picture(input: &FormInput, row: &FormRow, ctx: &DrawCtx) -> Shown {
        let Some(reference) = row.get(MEDIA) else {
            return if input.load == Load::Loading {
                Shown::Busy
            } else {
                Shown::Nothing
            };
        };
        let Ok(reference) = Reference::parse(reference) else {
            return Shown::Unavailable;
        };
        let bytes = match ctx.contents.content(&reference) {
            ContentOutcome::Bytes(bytes) => bytes,
            ContentOutcome::Missing => return Shown::Missing,
            ContentOutcome::Refused => return Shown::Refused,
            ContentOutcome::TooLarge => return Shown::TooLarge,
            // `NotAvailable` and every case a later version adds: the content cannot be had.
            _ => return Shown::Unavailable,
        };
        let kind = row.get(MEDIA_TYPE).unwrap_or_default();
        if !kind.starts_with("image/") || !is_picture(&bytes) {
            return Shown::Unreadable;
        }
        Shown::Picture(format!("data:{kind};base64,{}", STANDARD.encode(&bytes)))
    }
}

/// Do the bytes start like a picture the toolkit can decode (any format of the decoder, size read from the header)?
fn is_picture(bytes: &[u8]) -> bool {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()
        .and_then(|r| r.into_dimensions().ok())
        .is_some_and(|(w, h)| w > 0 && h > 0)
}

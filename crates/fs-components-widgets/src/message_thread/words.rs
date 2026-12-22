//! The words of the block `message-thread`: a catalog in English and German, and the chain that asks the host first.
//!
//! Pattern: Chain of Responsibility — the sentence of the host (`ctx.say`) answers first; when it answers with the key itself (it has
//! no sentence, the rule of `said_or`), the catalog of this block (`texts/*.mf2`, ADR 0057) answers. There is no table of words in code.

use fs_components_core::form_view::{DrawCtx, said_or};
use fs_components_mf2::{Mf2Texts, Source, check_pairs, language_files};

/// The two language files; `check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The id of the sentence `empty`.
pub const EMPTY: &str = "message-thread-empty";
/// The id of the sentence `busy`.
pub const BUSY: &str = "message-thread-busy";
/// The id of the sentence `partial`.
pub const PARTIAL: &str = "message-thread-partial";
/// The id of the sentence `failed`.
pub const FAILED: &str = "message-thread-failed";
/// The id of the sentence `missing`.
pub const MISSING: &str = "message-thread-missing";
/// The id of the sentence `unknown-author`.
pub const UNKNOWN_AUTHOR: &str = "message-thread-unknown-author";
/// The id of the sentence `unread`.
pub const UNREAD: &str = "message-thread-unread";
/// The id of the sentence `reply`.
pub const REPLY: &str = "message-thread-reply";
/// The id of the sentence `react`.
pub const REACT: &str = "message-thread-react";
/// The id of the sentence `retry`.
pub const RETRY: &str = "message-thread-retry";
/// The id of the sentence `show-more`.
pub const SHOW_MORE: &str = "message-thread-show-more";
/// The id of the sentence `body-cut`.
pub const BODY_CUT: &str = "message-thread-body-cut";
/// The id of the sentence `body-html-refused`.
pub const HTML_REFUSED: &str = "message-thread-body-html-refused";
/// The id of the sentence `body-unsupported`.
pub const UNSUPPORTED: &str = "message-thread-body-unsupported";
/// The id of the sentence `image`.
pub const IMAGE: &str = "message-thread-image";
/// The id of the sentence `image-missing`.
pub const IMAGE_MISSING: &str = "message-thread-image-missing";
/// The id of the sentence `image-refused`.
pub const IMAGE_REFUSED: &str = "message-thread-image-refused";
/// The id of the sentence `image-too-large`.
pub const IMAGE_TOO_LARGE: &str = "message-thread-image-too-large";
/// The id of the sentence `image-unavailable`.
pub const IMAGE_UNAVAILABLE: &str = "message-thread-image-unavailable";
/// The id of the sentence `image-unreadable`.
pub const IMAGE_UNREADABLE: &str = "message-thread-image-unreadable";
/// The id of the sentence `delivery-sent`.
pub const SENT: &str = "message-thread-delivery-sent";
/// The id of the sentence `delivery-delivered`.
pub const DELIVERED: &str = "message-thread-delivery-delivered";
/// The id of the sentence `delivery-failed`.
pub const NOT_DELIVERED: &str = "message-thread-delivery-failed";

/// Every id the block asks for (a test holds them equal to the catalog).
pub const KEYS: &[&str] = &[
    EMPTY,
    BUSY,
    PARTIAL,
    FAILED,
    MISSING,
    UNKNOWN_AUTHOR,
    UNREAD,
    REPLY,
    REACT,
    RETRY,
    SHOW_MORE,
    BODY_CUT,
    HTML_REFUSED,
    UNSUPPORTED,
    IMAGE,
    IMAGE_MISSING,
    IMAGE_REFUSED,
    IMAGE_TOO_LARGE,
    IMAGE_UNAVAILABLE,
    IMAGE_UNREADABLE,
    SENT,
    DELIVERED,
    NOT_DELIVERED,
];

/// Whether the shipped catalogs pair up (the same ids in both languages).
pub fn pairs_missing() -> Vec<String> {
    check_pairs(TEXTS)
}

/// The words of the block in the language of the reader.
pub struct Words<'a> {
    ctx: &'a DrawCtx,
    catalog: Mf2Texts,
}

impl<'a> Words<'a> {
    /// The words for `ctx`: its host first, then the catalog in its language.
    pub fn new(ctx: &'a DrawCtx) -> Self {
        Self {
            ctx,
            catalog: Mf2Texts::new(TEXTS, &ctx.locale),
        }
    }

    /// The sentence for `id`: the host's, else the catalog's.
    pub fn say(&self, id: &str) -> String {
        said_or((self.ctx.say)(id), id, &self.catalog.plain(id))
    }
}

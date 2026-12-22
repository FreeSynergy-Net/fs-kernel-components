//! The words of the block `picture-view`: a catalog in English and German, and the chain that asks the host first.
//!
//! Pattern: Chain of Responsibility — the sentence of the host (`ctx.say`) answers first; when it answers with the key itself (it has
//! no sentence, the rule of `said_or`), the catalog of this block (`texts/*.mf2`, ADR 0057) answers. There is no table of words in code.

use fs_components_core::form_view::{DrawCtx, said_or};
use fs_components_mf2::{Mf2Texts, Source, check_pairs, language_files};

/// The two language files; `check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The id of the sentence for no picture bound.
pub const EMPTY: &str = "picture-view-empty";
/// The id of the sentence for a reference the host knows no content for.
pub const MISSING: &str = "picture-view-missing";
/// The id of the sentence for content the host does not hand out (no reason is given).
pub const REFUSED: &str = "picture-view-refused";
/// The id of the sentence for content that is too big.
pub const TOO_LARGE: &str = "picture-view-too-large";
/// The id of the sentence for a host that has no content at all.
pub const UNAVAILABLE: &str = "picture-view-unavailable";
/// The id of the sentence for content that is no picture.
pub const UNREADABLE: &str = "picture-view-unreadable";
/// The id of the label of the licence line.
pub const LICENCE: &str = "picture-view-licence";

/// Every id the block asks for (a test holds them equal to the catalog).
pub const KEYS: &[&str] = &[
    EMPTY,
    MISSING,
    REFUSED,
    TOO_LARGE,
    UNAVAILABLE,
    UNREADABLE,
    LICENCE,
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

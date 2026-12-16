//! The words of the row-table.
//!
//! Pattern: Factory over embedded `MessageFormat` 2 files (ADR 0057) with the host first – a refusal or a label is a NAMED text object
//! (`row-table.layout-column-kept`, ...); the host's `say` answers it in the reader's language, and where the host has no such text the
//! component's own pair of files does. Nothing the person reads is a literal of the code.

use fs_components_core::form_view::DrawCtx;
use fs_components_form::sorting::SortState;
use fs_components_mf2::{Mf2Texts, Source, language_files};
use fs_components_words::{Args, TextId, Words};

use super::head::sorted_text;

/// The two language files; `fs_components_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The text named `key` in the reader's language: the host's first, else this component's.
#[must_use]
pub fn say(ctx: &DrawCtx, key: &str) -> String {
    let said = (ctx.say)(key);
    if said == key {
        Mf2Texts::new(TEXTS, &ctx.locale).plain(key)
    } else {
        said
    }
}

/// The accessible name of a head cell, "<title>, sorted ascending|descending": ONE message (`row-table.head-sorted`) with the
/// arguments `title` and `direction`, in the reader's language; none for an unsorted column. It is always the component's own
/// message (the host's `say` takes no arguments).
#[must_use]
pub fn head_label(ctx: &DrawCtx, title: &str, state: SortState) -> Option<String> {
    let direction = say(ctx, sorted_text(state)?.as_str());
    let args = Args::new()
        .text("title", title)
        .text("direction", direction);
    let said = Mf2Texts::new(TEXTS, &ctx.locale).say(&TextId::new("row-table.head-sorted"), &args);
    Some(said.text().to_owned())
}

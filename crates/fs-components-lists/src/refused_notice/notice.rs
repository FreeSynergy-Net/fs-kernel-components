//! What a view of the form `rows` shows when the list binding refuses the form: the reason, in words.
//!
//! Pattern: Adapter (a `BindRefused` in, an `Alert` of the shared state surfaces out) – a refused form is never an empty view and
//! never shown another way; the notice names what is wrong. The words are named text objects: the host's `say` first, else the
//! component's own pair of files (ADR 0057).

use fs_components_core::flat::BindRefused;
use fs_components_core::states::{Alert, Severity};
use fs_components_form::form_view::DrawCtx;
use fs_kernel_mf2::{Mf2Texts, Source, language_files};

/// The two language files; `fs_kernel_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub(crate) const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// The text named `key` in the reader's language: the host's first, else this component's.
fn say(ctx: &DrawCtx, key: &str) -> String {
    let said = (ctx.say)(key);
    if said == key {
        Mf2Texts::new(TEXTS, &ctx.locale).plain(key)
    } else {
        said
    }
}

/// The notice for a form the binding refused: the title and the words of the reason.
#[must_use]
pub(crate) fn refused_notice(ctx: &DrawCtx, refused: &BindRefused) -> Alert {
    Alert::new(Severity::Warn, &say(ctx, refused.0.text().as_str()))
        .id("rows-refused")
        .title(&say(ctx, "list.not-shown"))
}

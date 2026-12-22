//! The faces of the first frame: resolved before it, not during it.
//!
//! Pattern: Template Method step of `register_fonts` (the one place that sets fonts up) over the toolkit's face registry. The toolkit
//! resolves a face lazily: a lookup the preloaded faces cannot answer (a weight the preloaded face lacks) scans the system fonts at
//! that moment, so on a machine whose preloaded face is a static one the first normal-weight text came out in one family and the
//! first weight-600 text in another (measured: `DejaVu` at 400/500, Adwaita Sans at 600+). Here the system-UI family is asked of
//! fontconfig once and every weight the UI draws is resolved through the registry before the first frame, so the answer for each
//! weight is final and in ONE family. Foreign code stays untouched (CLAUDE.md 10): this only calls the toolkit's own public functions
//! in the right order.

use blinc_text::{GenericFont, global_font_registry, use_fontconfig_sans};

/// The weights the UI draws, shipped as data (`data/first-paint.toml`).
///
/// # Panics
/// When the shipped file is not what it says it is (a test reads it).
pub fn weights() -> Vec<u16> {
    let table: toml::Table = include_str!("../data/first-paint.toml")
        .parse()
        .expect("data/first-paint.toml is TOML");
    table["weights"]
        .as_array()
        .expect("weights is a list")
        .iter()
        .map(|w| {
            u16::try_from(w.as_integer().expect("a weight is a number")).expect("a weight fits u16")
        })
        .collect()
}

/// Settles the faces of the system UI before the first frame: the fontconfig sans as the `system-ui` family (a no-op where there is
/// no `fc-match`), then each weight of [`weights`] resolved for `system-ui` and the generic sans, upright.
///
/// Returns the family fontconfig chose, `None` where the platform list stays in place.
pub fn settle_faces() -> Option<String> {
    let chosen = use_fontconfig_sans();
    if let Ok(mut registry) = global_font_registry().lock() {
        for weight in weights() {
            for generic in [GenericFont::System, GenericFont::SansSerif] {
                // A miss is cached by the registry as a miss; the draw path then falls back as it always did.
                let _ = registry.load_generic_with_style(generic, weight, false);
            }
        }
    }
    chosen
}

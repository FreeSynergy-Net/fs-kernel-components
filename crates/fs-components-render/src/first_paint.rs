//! The faces of the first frame: resolved before it, not during it.
//!
//! Pattern: Template Method step of `register_fonts` (the one place that sets fonts up) over the toolkit's face registry. The toolkit
//! resolves a face lazily: a lookup the preloaded faces cannot answer (a weight the preloaded face lacks) scans the system fonts at
//! that moment, so on a machine whose preloaded face is a static one the first normal-weight text came out in one family and the
//! first weight-600 text in another (measured: `DejaVu` at 400/500, Adwaita Sans at 600+). Here the system-UI family is asked of
//! fontconfig once and every weight the UI draws is resolved through the registry before the first frame, so the answer for each
//! weight is final and in ONE family. Foreign code stays untouched (CLAUDE.md 10): this only calls the toolkit's own public functions
//! in the right order.

use std::sync::{Mutex, PoisonError};

use blinc_text::{GenericFont, global_font_registry, use_fontconfig_sans};

/// The stack the faces were settled for, and the family chosen for `system-ui`.
static SETTLED: Mutex<Option<(String, Option<String>)>> = Mutex::new(None);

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

/// The sans stack of the window's theme, as `font-family` lists it (`Adwaita Sans, Cantarell, ... , sans-serif`): what text with a
/// family of its own is drawn in.
pub fn window_stack() -> String {
    let theme = crate::bundle("");
    let sans = theme.light.typography().font_sans.clone();
    std::iter::once(sans.name)
        .chain(sans.fallbacks)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The family without the weight word a static instance carries (the face `Noto Sans SemiBold` belongs to the family `Noto Sans`).
pub fn family_base(name: &str) -> &str {
    const WORDS: [&str; 9] = [
        " Thin",
        " ExtraLight",
        " Light",
        " Regular",
        " Medium",
        " SemiBold",
        " ExtraBold",
        " Bold",
        " Black",
    ];
    WORDS
        .iter()
        .find_map(|w| name.strip_suffix(w))
        .unwrap_or(name)
}

/// Settles the faces before the first frame, in ONE family for the whole window: the family the theme's sans stack resolves to
/// (else fontconfig's sans) becomes the `system-ui` family, so text with a family of its own and text without one (the generic
/// `system-ui`) are drawn in the same family; then each weight of [`weights`] is resolved for the stack, `system-ui` and the generic
/// sans, upright, so no lookup is left for the frame.
///
/// Returns the family chosen for `system-ui`, `None` where the platform list stays in place.
pub fn settle_faces() -> Option<String> {
    let stack = window_stack();
    let mut done = SETTLED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((same, chosen)) = done.as_ref()
        && *same == stack
    {
        return chosen.clone();
    }
    let shared = global_font_registry();
    let first = shared
        .lock()
        .ok()?
        .resolve_styled(Some(&stack), GenericFont::System, 400, false)
        .map(|f| family_base(f.family_name()).to_owned())
        .filter(|f| f != "Unknown" && !f.is_empty());
    let chosen = match first {
        Some(family) => {
            shared
                .lock()
                .ok()?
                .set_system_ui_family(Some(family.clone()));
            Some(family)
        }
        // The stack names nothing installed that has a name: fontconfig's sans (takes the registry lock itself).
        None => use_fontconfig_sans(),
    };
    let mut registry = shared.lock().ok()?;
    for weight in weights() {
        let _ = registry.resolve_styled(Some(&stack), GenericFont::System, weight, false);
        for generic in [GenericFont::System, GenericFont::SansSerif] {
            // A miss is cached by the registry as a miss; the draw path then falls back as it always did.
            let _ = registry.load_generic_with_style(generic, weight, false);
        }
    }
    *done = Some((stack, chosen.clone()));
    chosen
}

/// A style was chosen: when the faces were settled for another stack (the style's own sans), settle them again, so the window still has
/// ONE family. Before `register_fonts` nothing is settled and nothing is done here (no font scan in a program that draws no window).
pub(crate) fn resettle_if_settled() {
    let settled = SETTLED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some();
    if settled {
        settle_faces();
    }
}

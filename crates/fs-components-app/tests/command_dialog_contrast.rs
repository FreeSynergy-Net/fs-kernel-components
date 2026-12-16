//! The complaint of a refused submit is small text in the error colour on the dialog ground: it reads (4.5:1) in every style,
//! light and dark.
//!
//! Tests: model test over the theme of each style; the two colours are read from the sheets, not assumed.
//!
//! Mutant (must turn the test red): `.fs-ask-problem` or the ground of `.fs-dlg` names another, paler variable.

use blinc_theme::{ColorScheme, ColorToken, ThemeState};
use fs_components_render::style_bundle;
use fs_components_styles::{Rgba, StyleId};

/// The variable the rule of `selector` gives `property`.
fn variable<'a>(sheet: &'a str, selector: &str, property: &str) -> &'a str {
    let rule = sheet
        .lines()
        .find(|l| l.starts_with(&format!("{selector} {{")))
        .unwrap_or_else(|| panic!("no rule {selector}"));
    let key = format!(" {property}: var(--");
    let at = rule
        .find(&key)
        .unwrap_or_else(|| panic!("{selector} has no {property}"));
    let after = &rule[at + key.len()..];
    after.split(')').next().expect("a closing bracket")
}

/// The colour of a variable in the theme that is set now.
fn colour(name: &str) -> Rgba {
    let token = match name {
        "error" => ColorToken::Error,
        "surface" => ColorToken::Surface,
        other => panic!("a variable this test does not know: --{other}"),
    };
    let c = ThemeState::get().color(token);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgba {
        r: byte(c.r),
        g: byte(c.g),
        b: byte(c.b),
        a: 255,
    }
}

#[test]
fn the_complaint_reads_on_the_dialog_ground_in_every_style() {
    let text = variable(fs_components_app::ASK_STYLES, ".fs-ask-problem", "color");
    let ground = variable(
        fs_components_widgets::dialogs::STYLES,
        ".fs-dlg",
        "background",
    );
    let mut bad = Vec::new();
    for id in StyleId::ALL {
        for dark in [false, true] {
            let scheme = if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            };
            ThemeState::init(style_bundle(id, ""), scheme);
            let ratio = colour(text).contrast(colour(ground));
            if ratio < 4.5 {
                bad.push(format!("{} dark={dark}: {ratio:.2}", id.name()));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

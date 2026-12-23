//! The ground of the carried card is opaque in every shipped style, light and dark: the colour its token resolves to has alpha 1.0
//! (a translucent token would let the text and the lines under the card shine through, whatever the layer does).
//!
//! Tests: unit tests over the style sheet and the theme of every style. Mutant: `--surface-elevated` of a style with alpha below 1.
//! Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

use blinc_theme::Theme;
use fs_components_render::StyleTheme;
use fs_components_styles::StyleId;
use fs_components_themes::style;
use fs_components_widgets::card::STYLES;

/// The token the rule of `.fs-card-ghost` takes its ground from.
fn ground_token() -> String {
    let rule = STYLES
        .lines()
        .find(|l| l.starts_with(".fs-card-ghost {"))
        .expect("the rule of the ghost");
    let at = rule
        .find("background: var(--")
        .expect("the ghost has a ground")
        + "background: var(--".len();
    rule[at..].split(')').next().unwrap().to_owned()
}

#[test]
fn the_ground_of_the_ghost_is_opaque_in_every_style_light_and_dark() {
    let token = ground_token();
    assert_eq!(
        token, "surface-elevated",
        "a new ground token needs its row here"
    );
    for id in StyleId::ALL {
        for dark in [false, true] {
            let theme = StyleTheme::new(style(id), dark);
            let alpha = theme.colors().surface_elevated.a;
            assert!(
                (alpha - 1.0).abs() < f32::EPSILON,
                "{} dark={dark}: --{token} has alpha {alpha}",
                id.name()
            );
        }
    }
}

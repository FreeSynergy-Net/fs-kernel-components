//! Pattern: Arrange-Act-Assert (the cut of `fit_cell` follows the text size of the theme that is on, never a fixed 14 px; card of 22.12.).

use std::sync::Arc;

use blinc_theme::{
    AnimationTokens, ColorScheme, ColorTokens, RadiusTokens, ShadowTokens, SpacingTokens, Theme,
    ThemeBundle, ThemeState, TypographyTokens,
};
use fs_components_lists::list_view::{fit_cell, fit_text};

/// The host theme with ONE change: the size of `text_sm`.
#[derive(Debug)]
struct Sized {
    inner: Arc<dyn Theme>,
    typography: TypographyTokens,
}

impl Sized {
    fn new(inner: Arc<dyn Theme>, text_sm: f32) -> Self {
        let mut typography = inner.typography().clone();
        typography.text_sm = text_sm;
        Self { inner, typography }
    }
}

impl Theme for Sized {
    fn name(&self) -> &'static str {
        "sized"
    }
    fn color_scheme(&self) -> ColorScheme {
        self.inner.color_scheme()
    }
    fn colors(&self) -> &ColorTokens {
        self.inner.colors()
    }
    fn typography(&self) -> &TypographyTokens {
        &self.typography
    }
    fn spacing(&self) -> &SpacingTokens {
        self.inner.spacing()
    }
    fn radii(&self) -> &RadiusTokens {
        self.inner.radii()
    }
    fn shadows(&self) -> &ShadowTokens {
        self.inner.shadows()
    }
    fn animations(&self) -> &AnimationTokens {
        self.inner.animations()
    }
}

const TEXT: &str = "A long label that must be cut somewhere in the middle of it";
/// What `fit_cell` takes off the width of a cell for its padding.
const CELL_PADDING: f32 = 36.0;

fn on(text_sm: f32) {
    let host = fs_components_render::host_theme_bundle();
    ThemeState::init(
        ThemeBundle::new(
            "sized",
            Sized::new(host.light.clone(), text_sm),
            Sized::new(host.dark.clone(), text_sm),
        ),
        ColorScheme::Light,
    );
}

#[test]
fn the_cut_of_a_cell_follows_the_text_size_of_the_theme() {
    // ONE test, so nothing else changes the global theme while it runs.
    let width = 240.0;
    on(14.0);
    let at_14 = fit_cell(TEXT, width);
    assert_eq!(at_14, fit_text(TEXT, width - CELL_PADDING, 14.0));
    on(22.0);
    let at_22 = fit_cell(TEXT, width);
    assert_eq!(
        at_22,
        fit_text(TEXT, width - CELL_PADDING, 22.0),
        "measured at the token"
    );
    assert!(
        at_22.chars().count() < at_14.chars().count(),
        "a bigger text is cut sooner: {at_14:?} vs {at_22:?}"
    );
    on(10.0);
    let at_10 = fit_cell(TEXT, width);
    assert!(
        at_10.chars().count() > at_14.chars().count(),
        "a smaller text is cut later"
    );
}

#[test]
fn the_cells_of_a_list_draw_at_the_size_the_fit_measures() {
    // measure and draw name the same token: the style sheet gives the text of a cell `--text-sm`
    let sheet = fs_components_lists::list_view::STYLES;
    assert!(
        sheet
            .lines()
            .any(|l| l.starts_with(".fs-list-cell-text") && l.contains("font-size: var(--text-sm)")),
        "the text of a list cell is drawn at --text-sm"
    );
}

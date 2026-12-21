//! No ground of a card is see-through: a card under the pointer, a held card, the place a carried card left and the ghost all take
//! opaque named tokens (`--card-hover-bg`, `--card-held-bg`, `--card-slot-bg`, `--surface-elevated`), never `--accent-subtle` (a 6 percent
//! wash of the text colour: the cell and the text beside the card shone through) and never an `opacity`.
//!
//! Tests: unit tests over the style sheet. Mutants: `background: var(--accent-subtle)` in `.fs-card-held`; `opacity: 0.4` in
//! `.fs-card-carried`. Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

use fs_components_widgets::card::STYLES;

fn rule(selector: &str) -> &'static str {
    STYLES
        .lines()
        .find(|l| l.starts_with(&format!("{selector} {{")))
        .unwrap_or_else(|| panic!("no rule {selector}"))
}

#[test]
fn the_grounds_of_a_card_are_opaque() {
    for (selector, token) in [
        (".fs-card:hover", "--card-hover-bg"),
        (".fs-card-hover", "--card-hover-bg"),
        (".fs-card-held", "--card-held-bg"),
        (".fs-card-carried", "--card-slot-bg"),
        (".fs-card-ghost", "--surface-elevated"),
    ] {
        let r = rule(selector);
        assert!(
            r.contains(&format!("background: var({token})")),
            "{selector} has not {token}: {r}"
        );
        assert!(
            !r.contains("accent-subtle") && !r.contains("opacity"),
            "{selector} is see-through: {r}"
        );
    }
}

#[test]
fn the_tokens_are_given_by_the_styles_crate() {
    for name in ["card-hover-bg", "card-held-bg", "card-slot-bg"] {
        assert!(
            fs_components_styles::styles::control_tokens::NAMES.contains(&name),
            "{name}"
        );
        assert!(
            fs_components_styles::styles::control_tokens::TOKENS.contains(&format!("--{name}:")),
            "{name}"
        );
    }
}

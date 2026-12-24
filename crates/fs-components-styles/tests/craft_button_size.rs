//! The size of a Craft button comes from tokens, and a floor keeps it a target a hand can hit.
//!
//! Pattern: Specification - the Craft sheet writes the padding and the label size of a button from the tokens `--button-padding-block`,
//! `--button-padding-inline` and `--button-label-size` (never a literal), the token set defines them with the smaller default the
//! user asked for (4 px 10 px, 11 px), and the sheet keeps `min-height: 24px` that no token lowers (found 24.12.2026: the install
//! buttons were 34 px high with long capital labels, too big).
//! Mutants: a literal `height: 34px` or `padding: 6px 10px` on `.craft-btn` -> red; no `min-height` -> red; a token name missing from
//! `NAMES` -> red.

use fs_components_styles::styles::control_tokens::{NAMES, TOKENS};
use fs_components_styles::styles::craft_sheet::SHEET;

fn rule_of(selector: &str) -> &'static str {
    let line = SHEET.lines().find(|l| l.trim_start().starts_with(selector));
    line.unwrap_or_else(|| panic!("no rule {selector}")).trim()
}

#[test]
fn the_button_takes_its_padding_from_the_tokens() {
    let rule = rule_of(".craft-btn {");
    assert!(
        rule.contains("padding: var(--button-padding-block) var(--button-padding-inline)"),
        "{rule}"
    );
    assert!(!rule.contains("height: 34px"), "{rule}");
}

#[test]
fn the_button_keeps_a_floor_that_no_token_lowers() {
    let rule = rule_of(".craft-btn {");
    assert!(rule.contains("min-height: 24px"), "{rule}");
}

#[test]
fn both_labels_take_their_size_from_the_token() {
    for selector in [".craft-btn-line-text {", ".craft-btn-fill-text {"] {
        let rule = rule_of(selector);
        assert!(
            rule.contains("font-size: var(--button-label-size)"),
            "{rule}"
        );
    }
}

#[test]
fn the_token_set_defines_the_three_tokens_smaller_than_before() {
    for (name, value) in [
        ("button-padding-block", "4px"),
        ("button-padding-inline", "10px"),
        ("button-label-size", "11px"),
    ] {
        assert!(NAMES.contains(&name), "{name} is not in NAMES");
        assert!(
            TOKENS.contains(&format!("--{name}: {value};")),
            "{name} is not {value} in TOKENS"
        );
    }
}

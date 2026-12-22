//! The buttons of Craft answer the pointer: an enabled button changes under it, a locked one stays flat.
//!
//! Pattern: Specification - the Craft sheet carries a hover rule for each look of an enabled button, drawn from theme tokens
//! (never a literal colour), and none for the locked class (found 23.12.2026: the install buttons showed no hover).

use fs_components_styles::styles::craft_sheet::SHEET;

fn rule_of<'a>(selector: &str) -> Option<&'a str> {
    SHEET
        .lines()
        .find(|l| l.trim_start().starts_with(selector))
        .map(str::trim)
}

#[test]
fn an_enabled_line_button_and_an_enabled_fill_button_change_under_the_pointer() {
    for selector in [".craft-btn-line-live:hover", ".craft-btn-fill-live:hover"] {
        let rule = rule_of(selector).unwrap_or_else(|| panic!("no rule {selector}"));
        assert!(rule.contains("background: var(--"), "{selector}: {rule}");
        assert!(
            !rule.contains('#'),
            "{selector} hard-codes a colour: {rule}"
        );
    }
}

#[test]
fn a_locked_button_has_no_hover_rule() {
    assert!(rule_of(".craft-btn-off:hover").is_none());
    assert!(
        SHEET.contains(".craft-btn-off {"),
        "the locked class stays dimmed"
    );
}

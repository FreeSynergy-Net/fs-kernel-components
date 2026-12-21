//! The drawn areas of the board (column, lane, head of a lane, frame) take named tokens of the styles crate, never colour literals.
//!
//! Tests: unit tests over the style sheet. Mutants: a literal colour in a board rule; a `--board-*` name the styles crate does not give.
//! Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

use fs_components_styles::styles::control_tokens::{NAMES, TOKENS};

#[test]
fn lanes_and_columns_use_named_tokens_the_theme_gives() {
    let sheet = fs_components_kanban::styles();
    for rule in [
        ".fs-board-cell {",
        ".fs-board-lane-cell {",
        ".fs-grid-rowhead {",
    ] {
        let line = sheet
            .lines()
            .find(|l| l.contains(rule) && l.contains("fs-board"))
            .unwrap_or_else(|| panic!("no rule {rule}"));
        assert!(
            !line.contains('#') && !line.contains("rgb"),
            "a colour literal in {rule}"
        );
    }
    for token in [
        "board-column-bg",
        "board-lane-bg",
        "board-lane-head-bg",
        "board-lane-frame",
    ] {
        assert!(
            NAMES.contains(&token),
            "{token} is not a token of the styles crate"
        );
        assert!(
            TOKENS.contains(&format!("--{token}:")),
            "{token} has no value"
        );
        assert!(
            sheet.contains(&format!("var(--{token})")),
            "{token} is not used"
        );
    }
}

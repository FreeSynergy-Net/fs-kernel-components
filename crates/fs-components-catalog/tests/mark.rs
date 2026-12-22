//! The key `mark` (contract 0.18): a source that fills the channel `mark` is bound only to a block that draws it or shows no record.
//! That `drawn` matches what the components do is held by `crates/fs-components/tests/draws_mark.rs`.
//!
//! Mutants (each must turn a test red): `check_mark` always answers Ok, or a block without the key counts as drawing it ->
//! `a_source_with_a_mark_is_refused_by_a_block_that_does_not_say_it`; `mark = "drawn"` taken off `code-editor`, `picture-view` or `message-thread` -> `..._can_be_held_to_it` and the list test.

use fs_components_catalog::{
    AcceptsCode, BLOCK_FILES, BlockCatalog, CONTRACT, MarkRule, read_blocks,
};

fn real() -> BlockCatalog {
    BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads")
}

#[test]
fn a_source_with_a_mark_is_refused_by_a_block_that_does_not_say_it() {
    let catalog = real();
    for name in ["search-hit", "tablist", "field-card", "program-row"] {
        let block = catalog.block(name).expect(name);
        let refused = block.check_mark(&["label", "mark"]).expect_err(name);
        assert_eq!(refused.code(), AcceptsCode::MarkNotDrawn, "{name}");
        assert!(block.check_mark(&["label"]).is_ok(), "{name}");
    }
    for name in [
        "contact-row",
        "grid",
        "table",
        "tree",
        "tile-grid",
        "select",
        "detail-page",
        "toolbar",
        "code-editor",
        "picture-view",
        "message-thread",
    ] {
        let block = catalog.block(name).expect(name);
        assert!(block.check_mark(&["label", "mark"]).is_ok(), "{name}");
    }
}

/// Every block that says `drawn` names its component and a form, so the conformance test over the registry
/// (`crates/fs-components/tests/draws_mark.rs`) can mount that component and see the mark; the list is the catalog's own.
#[test]
fn every_block_that_says_drawn_can_be_held_to_it() {
    let catalog = real();
    let drawn: Vec<_> = catalog
        .iter()
        .filter(|b| b.mark == MarkRule::Drawn)
        .collect();
    for name in ["code-editor", "picture-view", "message-thread"] {
        assert!(drawn.iter().any(|b| b.name.as_str() == name), "{name}");
    }
    for block in drawn {
        let name = block.name.as_str();
        assert!(block.widget.is_some(), "{name}: drawn, but no component");
        assert!(!block.forms.is_empty(), "{name}: drawn, but no form");
        assert!(block.check_mark(&["label", "mark"]).is_ok(), "{name}");
    }
}

#[test]
fn a_wrong_word_is_a_problem() {
    for bad in ["\"drawm\"", "true", "[\"drawn\"]"] {
        let text = format!("[block.a]\naccepts = []\nmark = {bad}\n");
        let problems = read_blocks("t.toml", &text).expect_err(bad);
        assert_eq!(problems[0].code(), AcceptsCode::LayoutInvalid, "{bad}");
    }
    let none = read_blocks("t.toml", "[block.a]\naccepts = []\n").expect("reads");
    assert_eq!(none[0].mark, MarkRule::Refused);
}

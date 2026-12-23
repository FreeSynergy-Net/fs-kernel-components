//! A card action that is locked (L-4, IO-2), and the target a reference field keeps for whoever adds such actions.
//!
//! Tests: the value (the refusal and its words), the drawn card (attributes; a click on the locked button runs nothing, a click on
//! the free one runs) and the field of the page (target and key per value).
//!
//! Mutants (each must turn a test red):
//! - a locked action is drawn like a free one (press wired)      -> `a_click_runs_the_free_action_and_never_the_locked_one`
//! - the locked button loses the reason from its spoken words    -> `a_locked_action_is_drawn_disabled_with_its_reason`
//! - the locked button is not drawn through `Disabled`           -> `a_locked_action_is_drawn_disabled_with_its_reason`
//! - a locked action without words says nothing                  -> `a_locked_action_without_words_still_says_what_it_is`
//! - the target check is dropped (a plain field has a key)       -> `a_field_keeps_a_key_only_with_a_target`

#![allow(clippy::pedantic)]

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use common::{Input, attr, layout_with, serial};
use fs_components_form::form_read::TargetType;
use fs_components_form::form_write::WriteRefused;
use fs_components_widgets::detail_page::Field;
use fs_components_widgets::field_card::STYLES;
use fs_components_widgets::{CardAction, FieldCard, icon_names};

fn counting(ran: &Arc<AtomicU32>) -> CardAction {
    let seen = Arc::clone(ran);
    CardAction::new(
        icon_names::EDIT_COPY,
        "Remove",
        Arc::new(move || {
            seen.fetch_add(1, Ordering::Relaxed);
        }),
    )
}

fn card(free: &Arc<AtomicU32>, blocked: &Arc<AtomicU32>, why: &str) -> FieldCard {
    FieldCard::new(icon_names::DIALOG_INFORMATION, "Package", "pkg-7")
        .action(counting(free))
        .action(counting(blocked).locked(WriteRefused::new("no-right"), why))
}

#[test]
fn a_locked_action_is_drawn_disabled_with_its_reason() {
    let _g = serial();
    let n = Arc::new(AtomicU32::new(0));
    let tree = layout_with(
        card(&n, &n, "You may not do this").build("c"),
        500.0,
        200.0,
        STYLES,
    );
    assert_eq!(attr(&tree, "c-action-0", "aria-disabled"), None);
    assert_eq!(
        attr(&tree, "c-action-0", "title").as_deref(),
        Some("Remove")
    );
    for (name, value) in [
        ("aria-disabled", "true"),
        ("data-state", "disabled"),
        ("tabindex", "0"),
        ("aria-label", "Remove (You may not do this)"),
    ] {
        assert_eq!(
            attr(&tree, "c-action-1", name).as_deref(),
            Some(value),
            "{name}"
        );
    }
}

#[test]
fn a_click_runs_the_free_action_and_never_the_locked_one() {
    let _g = serial();
    let (free, blocked) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let mut tree = layout_with(card(&free, &blocked, "no").build("c"), 500.0, 200.0, STYLES);
    let mut pointer = Input::new();
    pointer.click(&mut tree, "c-action-1");
    assert_eq!(blocked.load(Ordering::Relaxed), 0, "a locked action fired");
    pointer.click(&mut tree, "c-action-0");
    assert_eq!(free.load(Ordering::Relaxed), 1);
}

#[test]
fn a_locked_action_without_words_still_says_what_it_is() {
    let n = Arc::new(AtomicU32::new(0));
    let action = counting(&n).locked(WriteRefused::new("no-right"), "");
    assert_eq!(action.described(), "Remove");
    assert_eq!(action.locked, Some(WriteRefused::new("no-right")));
}

#[test]
fn a_field_keeps_a_key_only_with_a_target() {
    let keys = vec!["pkg-7".to_owned()];
    let reference =
        Field::new("Package", "Seven").referring(TargetType::parse("Package"), keys.clone());
    assert_eq!(reference.key_at(0), Some("pkg-7"));
    assert_eq!(Field::new("x", "v").referring(None, keys).key_at(0), None);
}

//! Kit row: every word a kind of the data file handles has a handler in the widget of that kind (the three widgets of the first move).
//!
//! Mutants (each must turn the test red; proven 23.12. by a temporary edit, then reverted):
//! - the board drops the handler of one word (`quick-entry`)       -> `every_word_the_board_handles_has_a_handler`
//! - the sorter drops the handler of one word (`line-end`)         -> `every_word_the_sortable_list_handles_has_a_handler`
//! - the card drops the handler of one word (`menu`)               -> `every_word_the_card_handles_has_a_handler`
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]

use fs_components_form::keymap::{Family, KeyMap, WidgetKind, parse_word};
use fs_components_kanban::{Action, BoardState, Card as BoardCard, Column, MemoryBoard};
use fs_components_widgets::card::keys::{Mode, Step, step};
use fs_components_widgets::sortable_list::{Item, Lane, Outcome, Sorter};
use fs_kernel_types::contract_name::CommandWord;

fn navigation_words(kind: &WidgetKind) -> Vec<CommandWord> {
    let map = KeyMap::standard();
    let words = map.handled(kind);
    assert!(
        !words.is_empty(),
        "the data file lists words for {}",
        kind.as_str()
    );
    words
        .into_iter()
        .filter(|w| map.family_of(w) == Some(Family::Navigation))
        .collect()
}

fn lanes() -> Vec<Lane> {
    ["a", "b"]
        .iter()
        .map(|l| {
            Lane::new(
                *l,
                l.to_uppercase(),
                ["1", "2", "3"]
                    .iter()
                    .map(|k| Item::new(format!("{l}{k}"), *k))
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn every_word_the_sortable_list_handles_has_a_handler() {
    let kind = WidgetKind::parse("sortable-list").unwrap();
    for word in navigation_words(&kind) {
        let used = [false, true].into_iter().any(|held| {
            let mut sorter = Sorter::new(lanes());
            let _ = sorter.set_cursor("a2");
            if held {
                let _ = sorter.grab("a2");
            }
            sorter.command(&word) != Outcome::Ignored
        });
        assert!(used, "the sorter has no handler for `{word}`");
    }
}

#[test]
fn every_word_the_card_handles_has_a_handler() {
    let kind = WidgetKind::parse("card").unwrap();
    for word in navigation_words(&kind) {
        let used = [Mode::Rest, Mode::Held, Mode::Carried, Mode::Locked]
            .into_iter()
            .any(|mode| step(mode, &word) != Step::Pass);
        assert!(used, "the card table has no row for `{word}`");
    }
}

fn board() -> MemoryBoard {
    let column = |key: &str, cards: &[&str]| {
        let mut c = Column::new(key, key);
        c.cards = cards
            .iter()
            .map(|k| BoardCard::new(k, &k.to_uppercase()))
            .collect();
        c
    };
    MemoryBoard::new(vec![
        column("todo", &["a", "b", "c"]),
        column("doing", &["d"]),
    ])
}

#[test]
fn every_word_the_board_handles_has_a_handler() {
    let kind = BoardState::kind();
    let source = board();
    for word in navigation_words(&kind) {
        // At the top of a lane, in the middle of it, holding a card, and in the second lane.
        let used = [0, 1, 2, 3].into_iter().any(|stage| {
            let mut state = BoardState::new(&source);
            let tell = |state: &mut BoardState, name: &str| {
                state.word(&parse_word(name).unwrap(), &source)
            };
            match stage {
                1 => {
                    tell(&mut state, "move-down");
                }
                2 => {
                    tell(&mut state, "activate");
                }
                3 => {
                    tell(&mut state, "move-right");
                }
                _ => {}
            }
            state.word(&word, &source) != Action::None
        });
        assert!(used, "the board has no handler for `{word}`");
    }
}

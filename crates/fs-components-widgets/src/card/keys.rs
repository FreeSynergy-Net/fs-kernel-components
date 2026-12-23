//! The keys of a card: who has the key, and what it means. One table, so no key means two things.
//!
//! Pattern: State (a pure table: the mode of the card x the ACTION WORD = what the card does). The words are those of the key map
//! (`data/key-actions.toml` of `fs-components-form`: `move-up`, `confirm`, `activate`, `cancel`, `menu` ...); which key means which word
//! is the map's, never this table's: the card names no key. The keyboard way to move a card is the sorter's (lift, walk, put down, give
//! up), not a second one. The container walks (it knows the cells); the card says only what the word meant.
//!
//! | Mode | Word | The card says |
//! |---|---|---|
//! | rest | `confirm` | `Activate` |
//! | rest | `activate` | `Toggle` = lift |
//! | rest | `menu` | `Menu` |
//! | rest | `cancel`, the walking words, others | `Pass` (the container's, the window's) |
//! | held | the walking words | `Walk(word)` = the container chooses the next place |
//! | held | `confirm`, `activate` | `Toggle` = put down |
//! | held | `cancel` | `Cancel` = give up |
//! | held | `menu` | `Pass` (a held card is not opened) |
//! | carried (by the pointer) | `cancel` | `Cancel` |
//! | carried (by the pointer) | every other word | `Pass` |
//! | locked | `confirm` | `Activate` (a locked card still opens) |
//! | locked | `activate` | `Refuse` (the reason is said, nothing is lifted) |
//! | locked | `menu` | `Menu`; every other word `Pass` |

use fs_components_form::keymap::word;
use fs_kernel_types::contract_name::{CheckedName, CommandWord};

/// How the card stands, as far as the keys are concerned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Not lifted.
    #[default]
    Rest,
    /// Lifted by the keyboard: the container chooses the place, a key puts it down.
    Held,
    /// Carried by the pointer.
    Carried,
    /// May not be lifted.
    Locked,
}

/// What a word means to the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Not the card's: the container or the window has it.
    Pass,
    /// The trigger `activate`.
    Activate,
    /// The trigger `menu`.
    Menu,
    /// Lift the card, or put the held one down.
    Toggle,
    /// Give up the hold.
    Cancel,
    /// Walk the held card toward the next place in this direction (the word is one of the moves of the key map).
    Walk(CommandWord),
    /// A locked card was asked to be lifted: say why.
    Refuse,
}

/// Is `word` one of the words that move a cursor or a held item?
fn walks(word: &CommandWord) -> bool {
    matches!(
        word.as_str(),
        word::MOVE_UP
            | word::MOVE_DOWN
            | word::MOVE_LEFT
            | word::MOVE_RIGHT
            | word::LINE_START
            | word::LINE_END
            | word::PAGE_UP
            | word::PAGE_DOWN
    )
}

/// What `word` means to a card in `mode`.
pub fn step(mode: Mode, word: &CommandWord) -> Step {
    let text = word.as_str();
    match mode {
        Mode::Rest => match text {
            word::CONFIRM => Step::Activate,
            word::ACTIVATE => Step::Toggle,
            word::MENU => Step::Menu,
            _ => Step::Pass,
        },
        Mode::Held => match text {
            word::CONFIRM | word::ACTIVATE => Step::Toggle,
            word::CANCEL => Step::Cancel,
            _ if walks(word) => Step::Walk(word.clone()),
            _ => Step::Pass,
        },
        Mode::Carried => match text {
            word::CANCEL => Step::Cancel,
            _ => Step::Pass,
        },
        Mode::Locked => match text {
            word::CONFIRM => Step::Activate,
            word::ACTIVATE => Step::Refuse,
            word::MENU => Step::Menu,
            _ => Step::Pass,
        },
    }
}

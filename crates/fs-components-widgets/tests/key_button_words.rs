//! One vocabulary: a key names the same word as the button of that action.
//!
//! Both files are read as they ship; a word that stands in both is one `CommandWord`, and it is an object action on the key
//! side (the key starts the bound workflow like the button). A word on one side only is allowed: most key words are
//! navigation (no button) and a button word may have no key yet.

use std::collections::BTreeSet;

use fs_components_actions::ActionWords;
use fs_components_commands::Platform;
use fs_components_form::keymap::{Family, KeyMap};
use fs_kernel_types::contract_name::{CheckedName, CommandWord};

#[test]
fn a_word_of_both_files_is_one_word_and_an_object_action() {
    let keys = KeyMap::shipped(Platform::Linux).expect("shipped key map");
    let buttons = ActionWords::shipped().expect("shipped button words");
    let key_words: BTreeSet<CommandWord> = keys.words().map(|(word, _)| word.clone()).collect();
    let button_words: BTreeSet<CommandWord> =
        buttons.all().map(|known| known.word().clone()).collect();

    let both: Vec<&CommandWord> = key_words.intersection(&button_words).collect();
    assert!(!both.is_empty(), "the two files share no word");
    for word in &both {
        assert_eq!(
            keys.family_of(word),
            Some(Family::ObjectAction),
            "{word} is a button word, so a key for it starts the workflow"
        );
    }
    println!(
        "key words without a button word: {:?}",
        key_words
            .difference(&button_words)
            .map(CommandWord::as_str)
            .collect::<Vec<_>>()
    );
    println!(
        "button words without a key word: {:?}",
        button_words
            .difference(&key_words)
            .map(CommandWord::as_str)
            .collect::<Vec<_>>()
    );
}

/// Object-action key words that have no button word yet. This list may only shrink: a word leaves it when its button exists.
const KEY_WORDS_WITHOUT_BUTTON: &[&str] = &["open"];

#[test]
fn every_object_action_key_word_is_a_button_word_or_on_the_shrink_only_list() {
    let keys = KeyMap::shipped(Platform::Linux).expect("shipped key map");
    let buttons = ActionWords::shipped().expect("shipped button words");
    let button_words: BTreeSet<&str> = buttons.all().map(|known| known.word().as_str()).collect();

    for (word, family) in keys.words() {
        if family != Family::ObjectAction {
            continue;
        }
        let listed = KEY_WORDS_WITHOUT_BUTTON.contains(&word.as_str());
        assert!(
            button_words.contains(word.as_str()) || listed,
            "{word} is an object-action key word with no button word: add the button word or (never) extend the shrink-only list"
        );
        assert!(
            !(listed && button_words.contains(word.as_str())),
            "{word} has a button word now: remove it from the shrink-only list"
        );
    }
}

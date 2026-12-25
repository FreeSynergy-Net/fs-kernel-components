//! The trigger file: the embedded one parses, a malformed one is refused with its typed error.
//!
//! Pattern: none (tests).
use fs_components_contract::{
    TriggerFileError, TriggerWord, TriggerWordError, TriggerWords, trigger_words,
};

#[test]
fn embedded_triggers_parse() {
    let words = TriggerWords::parse(fs_components_contract::TRIGGERS_FILE).expect("parses");
    assert_eq!(&words, trigger_words());
    for w in [
        "activate",
        "menu",
        "drop",
        "quick-add",
        "create",
        "select",
        "move",
        "move-many",
        "resize",
        "order",
        "connect",
        "connector-edit",
        "note",
        "view",
        "open",
        "sort",
        "reply",
        "react",
        "retry",
        "edit",
    ] {
        let word = TriggerWord::parse(w).expect("kebab");
        assert!(words.contains(&word), "{w}");
    }
    assert_eq!(words.len(), 20);
}

#[test]
fn a_malformed_file_is_refused_with_a_typed_error() {
    let p = |t: &str| TriggerWords::parse(t).unwrap_err();
    assert!(matches!(p("= ="), TriggerFileError::NotToml(_)));
    assert_eq!(p("x = 1"), TriggerFileError::NoWords);
    assert_eq!(p("[triggers]\nwords = [1]"), TriggerFileError::NoWords);
    assert_eq!(
        p("[triggers]\nwords = [\"A\"]"),
        TriggerFileError::BadWord("A".into())
    );
    assert_eq!(
        p("[triggers]\nwords = [\"-a\"]"),
        TriggerFileError::BadWord("-a".into())
    );
    assert_eq!(
        p("[triggers]\nwords = [\"\"]"),
        TriggerFileError::BadWord(String::new())
    );
    assert_eq!(
        p("[triggers]\nwords = [\"a\", \"a\"]"),
        TriggerFileError::Twice("a".into())
    );
}

#[test]
fn a_trigger_word_is_checked_once_when_it_is_made() {
    assert_eq!(
        TriggerWord::parse("quick-add").unwrap().as_str(),
        "quick-add"
    );
    assert_eq!("open".parse::<TriggerWord>().unwrap().to_string(), "open");
    assert_eq!(TriggerWord::parse(""), Err(TriggerWordError::Empty));
    for bad in ["Open", "a b", "-a", "a-", "a1", "ä"] {
        assert_eq!(
            TriggerWord::parse(bad),
            Err(TriggerWordError::NotKebab(bad.into())),
            "{bad}"
        );
    }
}

#[test]
fn the_words_hand_out_checked_words_not_text() {
    let words = trigger_words();
    let open = TriggerWord::parse("open").unwrap();
    assert!(words.contains(&open));
    assert!(!words.contains(&TriggerWord::parse("spin").unwrap()));
    assert!(words.iter().any(|w| w == &open));
}

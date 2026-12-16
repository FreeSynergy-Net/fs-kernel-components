//! The trigger file: the embedded one parses, a malformed one is refused with its typed error.
//!
//! Pattern: none (tests).
use fs_components_contract::{TriggerFileError, TriggerWords, trigger_words};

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
        "sort",
    ] {
        assert!(words.contains(w), "{w}");
    }
    assert_eq!(words.len(), 15);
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

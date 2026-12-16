//! The canvas slot words are legal trigger words of the contract (`contract/triggers.toml`).
//!
//! Pattern: none (tests).
use fs_components_form::form_write::trigger;

#[test]
fn every_canvas_slot_word_is_a_trigger_word() {
    let doc: toml::Table = include_str!("../data/slots.toml").parse().expect("parses");
    let names = doc["slots"]["names"].as_array().expect("a list");
    assert_ne!(names.as_slice(), []);
    for n in names {
        let word = n.as_str().expect("text");
        let checked = trigger::TriggerWord::parse(word).expect("kebab case");
        assert!(trigger::all().contains(&checked), "{word}");
    }
}

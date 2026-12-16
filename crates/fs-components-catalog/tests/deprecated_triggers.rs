//! The deprecated `TRIGGERS` adapter keeps its old shape: the five old words, all of them in the data file.
//!
//! Pattern: Adapter - the old name and shape over the new reader, held until the next breaking release.

#![allow(deprecated)]

use fs_components_catalog::{TRIGGERS, TriggerWord, trigger_words};

#[test]
fn the_old_five_are_in_the_data_file() {
    let five: [&str; 5] = TRIGGERS;
    assert_eq!(five.len(), 5);
    let new: Vec<&str> = trigger_words().iter().map(TriggerWord::as_str).collect();
    for word in TRIGGERS {
        assert!(
            new.contains(&word),
            "{word} is no trigger word of the data file"
        );
    }
}

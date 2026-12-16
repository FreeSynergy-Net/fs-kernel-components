//! The deprecated `trigger::ALL` adapter keeps its old shape: the five old words, all of them in the data file.
//!
//! Pattern: Adapter - the old name and shape over the new reader, held until the next breaking release.

#![allow(deprecated)]

use fs_components_form::form_write::trigger;

#[test]
fn the_old_five_are_in_the_data_file() {
    let five: [&str; 5] = trigger::ALL;
    assert_eq!(five.len(), 5);
    let new: Vec<&str> = trigger::all()
        .iter()
        .map(trigger::TriggerWord::as_str)
        .collect();
    for word in trigger::ALL {
        assert!(
            new.contains(&word),
            "{word} is no trigger word of the data file"
        );
    }
}

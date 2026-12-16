//! The deprecated `trigger::ALL` adapter still answers, with the words of the data file.
//!
//! Pattern: Adapter - the old name over the new reader, held until the next breaking release.

#![allow(deprecated)]

use fs_components_form::form_write::trigger;

#[test]
fn the_old_list_is_the_data_file() {
    let old: Vec<&str> = trigger::ALL.iter().copied().collect();
    let new: Vec<&str> = trigger::all().iter().collect();
    assert_eq!(old, new);
    assert!(trigger::ALL.contains(&trigger::ACTIVATE));
    assert!(trigger::ALL.contains(&trigger::MOVE));
}

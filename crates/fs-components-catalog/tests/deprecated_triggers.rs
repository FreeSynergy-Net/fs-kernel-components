//! The deprecated `TRIGGERS` adapter still answers, with the words of the data file.
//!
//! Pattern: Adapter - the old name over the new reader, held until the next breaking release.

#![allow(deprecated)]

use fs_components_catalog::{TRIGGERS, trigger_words};

#[test]
fn the_old_list_is_the_data_file() {
    let old: Vec<&str> = TRIGGERS.iter().copied().collect();
    let new: Vec<&str> = trigger_words().iter().collect();
    assert_eq!(old, new);
    assert!(TRIGGERS.contains(&"activate"));
    assert!(TRIGGERS.contains(&"move"));
}

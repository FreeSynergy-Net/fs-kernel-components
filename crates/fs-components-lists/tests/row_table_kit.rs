//! The kit rows of the row-table objects (CUT-table-kinds, part 1): the sort cycle, the layout, the stores and a handle (the fake).
//!
//! Pattern: Object Mother – the samples of `row_table::fake`.

use std::sync::Arc;

use fs_components_form::capability::Sorts;
use fs_components_form::sorting::Sorting;
use fs_components_form::view_choice::ViewName;
use fs_components_lists::row_table::fake::{FakeRowTable, key, sample_defaults, sample_view};
use fs_components_lists::row_table::kit::{
    check_layout, check_row_table, check_sort_cycle, check_sorting, check_store,
};
use fs_components_lists::row_table::{MemoryStore, NoStore, RowTableView, WidthLimits};
use fs_components_lists::table::kind::ColumnWidth;
use fs_types::contract_name::CheckedName;

#[test]
fn the_sort_cycle_holds() {
    assert_eq!(check_sort_cycle(), []);
}

#[test]
fn a_sorting_state_holds() {
    assert_eq!(
        check_sorting(&Sorting::new(), &key("name"), &key("size")),
        []
    );
}

#[test]
fn the_layout_holds_over_the_sample_columns() {
    assert_eq!(
        check_layout(&sample_defaults(), &WidthLimits::standard()),
        []
    );
}

#[test]
fn the_data_limits_are_valid_and_a_bad_file_is_refused() {
    let limits = WidthLimits::standard();
    assert!(limits.least().pixels() > 0);
    assert!(WidthLimits::parse("[width]\nleast = 500\nmost = 40").is_err());
    assert!(WidthLimits::parse("nonsense").is_err());
}

#[test]
fn the_memory_store_holds_and_the_null_store_does_not_keep() {
    let (a, b) = (sample_view(), ViewName::parse("other").expect("a word"));
    assert_eq!(check_store(&MemoryStore::default(), &a, &b), []);
    // counter test: a store that keeps nothing fails the round trip row
    assert_eq!(
        check_store(&NoStore, &a, &b).len(),
        1,
        "only the round trip row fails"
    );
}

#[test]
fn a_fake_row_table_holds_and_its_choice_survives_a_reopen() {
    let store = Arc::new(MemoryStore::default());
    let handle = FakeRowTable::over(store.clone());
    assert_eq!(check_row_table(&handle, &*store), []);
    let again = FakeRowTable::over(store);
    let wide = again.columns().layout().width_of(&key("size"));
    assert_eq!(
        wide.map(ColumnWidth::pixels),
        Some(333),
        "kept by the store, read by the next handle"
    );
    assert!(
        again.sorted_by().is_none(),
        "the sort is not kept, only the columns"
    );
}

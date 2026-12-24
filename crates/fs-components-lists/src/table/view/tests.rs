//! Tests of the table view: the column numbers a screen reader is told.
//!
//! Pattern: none (tests).

use super::Table;
use crate::fit::Columns;
use crate::grid::Column;
use crate::table::count::{colcount, colindexed};
use blinc_layout::ElementBuilder;

fn three_columns_middle_dropped() -> Table {
    let cols = vec![
        Column::new("a", "A"),
        Column::new("b", "B"),
        Column::new("c", "C"),
    ];
    let mut table = Table::new(cols, vec![vec!["1".into(), "2".into(), "3".into()]]);
    table.fitted = Some(Columns::fixed(vec![100.0, 0.0, 100.0]));
    table
}

fn has(classes: &[std::sync::Arc<str>], wanted: &str) -> bool {
    classes.iter().any(|c| &**c == wanted)
}

#[test]
fn a_table_with_a_dropped_middle_column_counts_all_and_the_shown_cells_keep_their_real_column() {
    let table = three_columns_middle_dropped();
    let root = table.build();
    assert!(has(root.element_classes(), "aria-colcount=3"));
    // the head and every cell are made by `frame`: the first is column 1, the last (after the gap) column 3, not 2
    assert!(has(
        table.frame("h0".into(), "columnheader", 0).classes(),
        "aria-colindex=1"
    ));
    assert!(has(
        table.frame("h2".into(), "columnheader", 2).classes(),
        "aria-colindex=3"
    ));
    assert!(has(
        table.cell("c2".into(), "3", "cell", "t", 2).classes(),
        "aria-colindex=3"
    ));
}

#[test]
fn the_cells_name_their_real_column_when_a_total_is_given_or_a_column_is_dropped() {
    assert!(colindexed(None, true));
    assert!(colindexed(Some((3, 3)), false));
    assert!(!colindexed(None, false));
}

#[test]
fn a_dropped_column_still_counts_and_the_callers_total_wins() {
    assert_eq!(colcount(None, 5, true), Some(5));
    assert_eq!(colcount(None, 5, false), None);
    assert_eq!(colcount(Some((10, 8)), 5, true), Some(8));
}

//! The widths of the columns.
//!
//! Pattern: none — checks of pure functions.
//!
//! Tests: the three cases of the sharing (all wishes fit, only the words fit, not even the words fit) and the cut of a word.

use crate::fit::{Columns, share};

fn near(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 0.01, "{got:?} instead of {want:?}");
    }
}

#[test]
fn what_is_left_over_the_wishes_is_shared_evenly() {
    near(&share(&[50.0, 60.0], &[100.0, 60.0], 200.0), &[120.0, 80.0]);
}

#[test]
fn every_column_keeps_its_longest_word_and_the_rest_goes_to_who_wishes_more() {
    let got = share(&[100.0, 100.0], &[100.0, 300.0], 300.0);
    near(&got, &[100.0, 200.0]);
}

#[test]
fn where_the_words_do_not_fit_the_narrow_column_stays_whole() {
    near(
        &share(&[40.0, 300.0, 100.0], &[40.0, 300.0, 100.0], 340.0),
        &[40.0, 200.0, 100.0],
    );
}

#[test]
fn a_word_wider_than_its_column_ends_in_an_ellipsis_and_the_others_stay() {
    let long = "x".repeat(200);
    let cells = [format!("ab {long}\ncd"), "ab".to_owned()];
    let columns = Columns::of(["h", "h"].into_iter(), &[&cells], 0.0, 200.0);
    let shown = columns.words(0, &cells[0], false);
    assert!(shown.starts_with("ab x"), "{shown}");
    assert!(shown.ends_with("\u{2026}\ncd"), "{shown}");
    assert!(columns.width(0) > columns.width(1));
}

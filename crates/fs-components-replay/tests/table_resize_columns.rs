//! The table after a window resize (installer bug of 22.12.2026), part 1: the columns equal a fresh build and a chosen row moves no column.
//!
//! Real offscreen UI (needs a graphics adapter and the feature `headless`; without an adapter the tests say so and return).
//!
//! Pattern: none (tests).
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

mod table_resize_support;

use table_resize_support::*;

#[test]
fn k_table_resize_1_the_columns_equal_those_of_a_fresh_build_after_every_resize() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        for scheme in SCHEMES {
            let Some(mut w) = window(kind, 1200, scheme) else {
                return;
            };
            for size in SIZES {
                w.resize(size);
                let fresh = fresh(kind, size, scheme).widths();
                assert!(
                    close(&w.widths(), &fresh),
                    "{kind:?} {scheme:?} {size}: {:?} is not {fresh:?}",
                    w.widths()
                );
                assert_whole_words(&w, &format!("{kind:?} {scheme:?} {size}"));
            }
        }
    }
}

#[test]
fn k_table_resize_2_choosing_a_row_changes_no_column_and_no_word_breaks() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        for scheme in SCHEMES {
            // the chosen row is drawn heavier (600): a measure at a lighter weight would break its words
            for size in [900u32, 1000] {
                let Some(mut w) = window(kind, size, scheme) else {
                    return;
                };
                let before = w.widths();
                w.ui.click(&kind.row(1));
                w.ui.settle();
                let chosen = match kind {
                    Kind::Table => ".fs-table-row-selected",
                    Kind::Grid => ".fs-grid-row-selected",
                };
                assert!(
                    w.ui.find(chosen).is_some(),
                    "{kind:?}: the row is not chosen"
                );
                assert!(
                    close(&before, &w.widths()),
                    "{kind:?} {size}: choosing moved a column"
                );
                assert_whole_words(&w, &format!("{kind:?} {scheme:?} {size} chosen"));
                // and a resize after the choice still follows
                w.resize(size + 380);
                assert!(
                    close(&w.widths(), &fresh(kind, size + 380, scheme).widths()),
                    "{kind:?}: the columns after choosing and growing are not those of a fresh build"
                );
            }
        }
    }
}

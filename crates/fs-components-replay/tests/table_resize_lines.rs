//! The table after a window resize, part 3: the line box holds the descenders, and a long drag keeps one region.
//!
//! Real offscreen UI (needs a graphics adapter and the feature `headless`; without an adapter the tests say so and return).
//!
//! Pattern: none (tests).
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

mod table_resize_support;

use blinc_theme::ColorScheme;
use table_resize_support::*;

#[test]
fn k_table_resize_5_the_last_row_holds_the_whole_line_box_with_its_descenders() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        for scheme in SCHEMES {
            for size in [900u32, 1920] {
                let Some(w) = window(kind, size, scheme) else {
                    return;
                };
                let row = w.bounds(&kind.row(4)).expect("last row");
                let line = fs_components_lists_text_size() * 1.2;
                for c in 0..5 {
                    let cell = kind.cell(4, c);
                    let Some(node) = w.ui.find(&cell) else {
                        continue;
                    };
                    let tree = w.ui.tree();
                    let t = tree
                        .layout_tree
                        .children(node)
                        .first()
                        .and_then(|t| tree.get_absolute_bounds(*t))
                        .expect("text");
                    assert!(
                        t.height + 0.5 >= line,
                        "{kind:?} {size}: text {c} is {} high, a line box is {line}",
                        t.height
                    );
                    assert!(
                        t.y + t.height <= row.1 + row.3 + 0.01,
                        "{kind:?} {size}: text {c} leaves its row"
                    );
                }
            }
        }
    }
}

/// The size the theme draws a cell text at (`--text-sm`).
fn fs_components_lists_text_size() -> f32 {
    blinc_theme::ThemeState::get().typography().text_sm
}

#[test]
fn k_table_resize_6_a_drag_through_five_hundred_widths_keeps_one_region_and_ends_on_the_fresh_measure()
 {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        let Some(mut w) = window(kind, 1200, ColorScheme::Light) else {
            return;
        };
        // the regions are named once per view (no name per width), so a drag holds no state per width
        for step in 0..500u32 {
            w.resize(700 + (step * 7) % 900);
        }
        w.resize(1280);
        assert!(
            close(&w.widths(), &fresh(kind, 1280, ColorScheme::Light).widths()),
            "{kind:?}: after a drag the columns are not those of a fresh build"
        );
        assert_whole_words(&w, &format!("{kind:?} after a drag"));
    }
}

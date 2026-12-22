//! The table after a window resize, part 2: a narrow pane keeps the rows inside it, and a head never wraps.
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
fn k_table_resize_3_a_table_narrower_than_its_floor_stays_inside_its_pane_and_covers_no_sibling() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        let Some(mut w) = window(kind, 1200, ColorScheme::Light) else {
            return;
        };
        // a grid keeps every column (its cell cursor walks them), so it has no way below 36 px per column (a card in CHECKLIST.md)
        let sizes: &[u32] = match kind {
            Kind::Table => &[300, 200, 1200],
            Kind::Grid => &[300, 1200],
        };
        for &size in sizes {
            w.resize(size);
            let pane = w.bounds("#pane").expect("pane");
            let sibling = w.bounds("#sibling").expect("sibling");
            for r in 0..5 {
                let row = w.bounds(&kind.row(r)).expect("row");
                assert!(
                    row.0 + row.2 <= pane.0 + pane.2 + 0.6,
                    "{kind:?} {size}: row {r} ends at {} beyond its pane ({})",
                    row.0 + row.2,
                    pane.0 + pane.2
                );
                assert!(
                    row.0 + row.2 <= sibling.0 + 0.6,
                    "{kind:?} {size}: row {r} covers the sibling"
                );
            }
        }
    }
}

impl Window {
    /// `(x, y, w, h)` of the text of the head of column `c`.
    fn head_text(&self, c: usize) -> Option<(f32, f32, f32, f32)> {
        let cell = match self.kind {
            Kind::Table => format!("#rows-head-{c}"),
            Kind::Grid => format!("#rows-headcell-{}", COLS[c]),
        };
        let node = self.ui.find(&cell)?;
        let tree = self.ui.tree();
        let b = tree.get_absolute_bounds(*tree.layout_tree.children(node).first()?)?;
        Some((b.x, b.y, b.width, b.height))
    }
}

#[test]
fn k_table_resize_4_a_head_never_wraps_and_is_whole_where_its_column_is_wide_enough() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for kind in KINDS {
        for scheme in SCHEMES {
            // the whole head: its width where nothing is cut (a very wide window)
            let Some(wide) = window(kind, 4000, scheme) else {
                return;
            };
            let whole: Vec<Option<f32>> = (0..5).map(|c| wide.head_text(c).map(|b| b.2)).collect();
            for size in [900u32, 1920] {
                let w = fresh(kind, size, scheme);
                for c in 0..5 {
                    let Some(b) = w.head_text(c) else { continue };
                    assert!(
                        b.3 < 20.0,
                        "{kind:?} {scheme:?} {size}: head {c} wraps ({} px high)",
                        b.3
                    );
                }
                if size == 1920 {
                    // 1920: every column is wide, so no head is cut
                    for c in 0..5 {
                        let (Some(b), Some(Some(full))) = (w.head_text(c), whole.get(c)) else {
                            continue;
                        };
                        assert!(
                            (b.2 - full).abs() < 1.5,
                            "{kind:?} {scheme:?} 1920: head {c} is cut ({} of {full})",
                            b.2
                        );
                    }
                }
            }
        }
    }
}

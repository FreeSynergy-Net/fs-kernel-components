//! The table after a window resize (installer bug of 22.12.2026): the columns come from the real pane width at EVERY build, a chosen row
//! does not change the measure of the others, no word is broken per character, and a table narrower than its floor stays in its pane.
//! Real offscreen UI (needs a graphics adapter and the feature `headless`; without an adapter the tests say so and return).
//!
//! Pattern: none (tests).
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_form::page_scope::{MemoryScope, PageScope};
use fs_components_lists::grid::STYLES as GRID_STYLES;
use fs_components_lists::table::STYLES as TABLE_STYLES;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

/// Blinc keeps theme and reactive state in process-wide singletons: one surface at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text").labelled(format!("offers.{f}")))
            .collect(),
        choices: Vec::new(),
    }
}

fn input() -> FormInput {
    let row = |key: &str, label: &str, v: &str, k: &str, s: &str| {
        FormRow::of(key, &[("label", label)])
            .with_values("columns", &[("version", v), ("kind", k), ("source", s)])
    };
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: vec![
            row("a", "Workbench", "0.15.0", "Module", "freesynergy"),
            row("b", "Versioning", "0.3.1", "Frontend", "freesynergy"),
            row("c", "People", "1.2.0", "Program", "community"),
            row("d", "Groups", "0.9.9", "Module", "freesynergy"),
            row(
                "e",
                "freesynergy-installer",
                "0.0.4",
                "Program",
                "freesynergy",
            ),
        ],
        channels: vec![channel("columns", &["version", "kind", "source"])],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(scope: Arc<dyn PageScope>) -> DrawCtx {
    DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default().with_option("scope", "offers"),
        (StyleId::Admin, false),
        Arc::new(|k| match k {
            "offers.version" => "Version".to_owned(),
            "offers.kind" => "Kind".to_owned(),
            "offers.source" => "Source".to_owned(),
            "channel.label" => "Name".to_owned(),
            other => other.to_owned(),
        }),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
    .with_page_scope(scope)
}

/// The two kinds that share the fitting code, and how their cells are named.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Table,
    Grid,
}

const KEYS: [&str; 5] = ["a", "b", "c", "d", "e"];
const COLS: [&str; 4] = ["label", "version", "kind", "source"];

impl Kind {
    fn view(self) -> Box<dyn BlincFormView> {
        match self {
            Kind::Table => Box::new(fs_components_lists::table::form_view::View),
            Kind::Grid => Box::new(fs_components_lists::grid::form_view::View),
        }
    }

    fn cell(self, r: usize, c: usize) -> String {
        match self {
            Kind::Table => format!("#rows-cell-{r}-{c}"),
            Kind::Grid => format!("#rows-cell-{}-{}", KEYS[r], COLS[c]),
        }
    }

    fn row(self, r: usize) -> String {
        match self {
            Kind::Table => format!("#rows-row-{r}"),
            Kind::Grid => format!("#rows-row-{}", KEYS[r]),
        }
    }
}

/// The window: a table pane (60 %) beside a sibling pane (40 %), as the installer's split.
struct Window {
    ui: Headless,
    kind: Kind,
    size: Arc<AtomicU32>,
}

fn window(kind: Kind, width: u32, scheme: ColorScheme) -> Option<Window> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(width, 600).ok()?;
    ui.theme(
        fs_components_render::host_theme_bundle().with_css(format!("{TABLE_STYLES}{GRID_STYLES}")),
        scheme,
    );
    let scope = MemoryScope::default();
    let mounted = kind.view().mount(input(), ctx(Arc::new(scope)));
    let size = Arc::new(AtomicU32::new(width));
    let shared = Arc::clone(&size);
    ui.mount(move |_| {
        let total = shared.load(Ordering::SeqCst) as f32;
        let pane = (total * 0.6).floor();
        div()
            .flex_row()
            .w(total)
            .child(
                div()
                    .id("pane")
                    .w(pane)
                    .h(560.0)
                    .child(mounted.build(pane, 560.0)),
            )
            .child(div().id("sibling").w(total - pane).h(40.0))
    });
    ui.settle();
    Some(Window { ui, kind, size })
}

impl Window {
    /// The window is as wide as a window is resized to; the pane follows (the mount runs again at the new size).
    fn resize(&mut self, width: u32) {
        self.size.store(width, Ordering::SeqCst);
        self.ui.resize(width, 600);
        self.ui.settle();
    }

    fn bounds(&self, sel: &str) -> Option<(f32, f32, f32, f32)> {
        let node = self.ui.find(sel)?;
        let b = self.ui.tree().get_absolute_bounds(node)?;
        Some((b.x, b.y, b.width, b.height))
    }

    /// The widths of the cells of every row (a dropped column has no cell).
    fn widths(&self) -> Vec<Vec<f32>> {
        (0..5)
            .map(|r| {
                (0..4)
                    .filter_map(|c| self.bounds(&self.kind.cell(r, c)))
                    .map(|b| b.2)
                    .collect()
            })
            .collect()
    }

    /// The height of the text of every cell (a text that wrapped is taller than one line) and whether it is wider than its cell.
    fn texts(&self) -> Vec<(f32, bool)> {
        let mut out = Vec::new();
        for r in 0..5 {
            for c in 0..4 {
                let cell = self.kind.cell(r, c);
                let Some(cb) = self.bounds(&cell) else {
                    continue;
                };
                let Some(node) = self.ui.find(&cell) else {
                    continue;
                };
                let tree = self.ui.tree();
                let Some(tb) = tree
                    .layout_tree
                    .children(node)
                    .first()
                    .and_then(|t| tree.get_absolute_bounds(*t))
                else {
                    continue;
                };
                let tb = (tb.x, tb.y, tb.width, tb.height);
                out.push((tb.3, tb.2 > cb.2 + 0.6));
            }
        }
        out
    }
}

fn fresh(kind: Kind, width: u32, scheme: ColorScheme) -> Window {
    window(kind, width, scheme).expect("surface")
}

fn close(a: &[Vec<f32>], b: &[Vec<f32>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| (p - q).abs() < 0.6))
}

const SIZES: [u32; 4] = [1200, 900, 1280, 1920];
const KINDS: [Kind; 2] = [Kind::Table, Kind::Grid];
const SCHEMES: [ColorScheme; 2] = [ColorScheme::Light, ColorScheme::Dark];

/// No cell text is taller than one line (a word broken per character would stand in several lines) or wider than its cell.
fn assert_whole_words(w: &Window, what: &str) {
    for (height, too_wide) in w.texts() {
        assert!(
            height < 20.0,
            "{what}: a cell text of {height} px height wraps"
        );
        assert!(!too_wide, "{what}: a cell text is wider than its cell");
    }
}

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
            // 560 is tight: the chosen row is drawn heavier, so a measure at the light weight would break its words
            for size in [900u32, 560] {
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

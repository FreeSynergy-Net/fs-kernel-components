//! Shared helpers of the table resize kit rows: the offscreen window (table or grid beside a sibling pane) and the word checks.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic, dead_code)]
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_core::form_view::prelude::BlincFormView;
use fs_components_form::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::page_scope::{MemoryScope, PageScope};
use fs_components_lists::grid::STYLES as GRID_STYLES;
use fs_components_lists::table::STYLES as TABLE_STYLES;
use fs_components_styles::StyleId;
use fs_kernel_words::Locale;

/// Blinc keeps theme and reactive state in process-wide singletons: one surface at a time.
pub static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text").labelled(format!("offers.{f}")))
            .collect(),
        choices: Vec::new(),
    }
}

pub fn input() -> FormInput {
    let row = |key: &str, label: &str, v: &str, k: &str, s: &str, d: &str| {
        FormRow::of(key, &[("label", label)]).with_values(
            "columns",
            &[
                ("version", v),
                ("kind", k),
                ("source", s),
                ("description", d),
            ],
        )
    };
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: vec![
            row(
                "a",
                "Workbench",
                "0.15.0",
                "Module",
                "freesynergy",
                "Where the work is done, all in one place",
            ),
            row(
                "b",
                "Versioning",
                "0.3.1",
                "Frontend",
                "freesynergy",
                "Every change kept",
            ),
            row(
                "c",
                "People",
                "1.2.0",
                "Program",
                "community",
                "Contacts and groups",
            ),
            row(
                "d",
                "Groups",
                "0.9.9",
                "Module",
                "freesynergy",
                "Who belongs where",
            ),
            row(
                "e",
                "Zentinel 26.11_6",
                "0.0.4",
                "Program",
                "freesynergy",
                "gypsy_jump quickly by the proxy",
            ),
        ],
        channels: vec![channel(
            "columns",
            &["version", "kind", "source", "description"],
        )],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

pub fn ctx(scope: Arc<dyn PageScope>) -> DrawCtx {
    DrawCtx::new(
        fs_components_form::form_view::PlaceInfo::default().with_option("scope", "offers"),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(|k| match k {
            "offers.version" => "Version".to_owned(),
            "offers.kind" => "Kind".to_owned(),
            "offers.source" => "Source".to_owned(),
            "offers.description" => "Kurzbeschreibung".to_owned(),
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
pub enum Kind {
    Table,
    Grid,
}

pub const KEYS: [&str; 5] = ["a", "b", "c", "d", "e"];
pub const COLS: [&str; 5] = ["label", "version", "kind", "source", "description"];

impl Kind {
    pub fn view(self) -> Box<dyn BlincFormView> {
        match self {
            Kind::Table => Box::new(fs_components_lists::table::form_view::View),
            Kind::Grid => Box::new(fs_components_lists::grid::form_view::View),
        }
    }

    pub fn cell(self, r: usize, c: usize) -> String {
        match self {
            Kind::Table => format!("#rows-cell-{r}-{c}"),
            Kind::Grid => format!("#rows-cell-{}-{}", KEYS[r], COLS[c]),
        }
    }

    pub fn row(self, r: usize) -> String {
        match self {
            Kind::Table => format!("#rows-row-{r}"),
            Kind::Grid => format!("#rows-row-{}", KEYS[r]),
        }
    }
}

/// The window: a table pane (60 %) beside a sibling pane (40 %), as the installer's split.
pub struct Window {
    pub ui: Headless,
    pub kind: Kind,
    pub size: Arc<AtomicU32>,
    pub scheme: ColorScheme,
}

pub fn window(kind: Kind, width: u32, scheme: ColorScheme) -> Option<Window> {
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
    Some(Window {
        ui,
        kind,
        size,
        scheme,
    })
}

impl Window {
    /// The window is as wide as a window is resized to; the pane follows (the mount runs again at the new size).
    pub fn resize(&mut self, width: u32) {
        self.size.store(width, Ordering::SeqCst);
        self.ui.resize(width, 600);
        self.ui.settle();
    }

    pub fn bounds(&self, sel: &str) -> Option<(f32, f32, f32, f32)> {
        let node = self.ui.find(sel)?;
        let b = self.ui.tree().get_absolute_bounds(node)?;
        Some((b.x, b.y, b.width, b.height))
    }

    /// The widths of the cells of every row (a dropped column has no cell).
    pub fn widths(&self) -> Vec<Vec<f32>> {
        (0..5)
            .map(|r| {
                (0..5)
                    .filter_map(|c| self.bounds(&self.kind.cell(r, c)))
                    .map(|b| b.2)
                    .collect()
            })
            .collect()
    }

    /// `(row, column, text width, text wider than its cell)` of every cell of the four columns of single words (the last column is
    /// the flexible one, and "Zentinel 26.11_6" may wrap at its space).
    pub fn texts(&self) -> Vec<(usize, usize, f32, bool)> {
        let mut out = Vec::new();
        for r in 0..5 {
            for c in 0..4 {
                if (r, c) == (4, 0) {
                    continue;
                }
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
                out.push((r, c, tb.width, tb.width > cb.2 + 0.6));
            }
        }
        out
    }
}

pub fn fresh(kind: Kind, width: u32, scheme: ColorScheme) -> Window {
    window(kind, width, scheme).expect("surface")
}

pub fn close(a: &[Vec<f32>], b: &[Vec<f32>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| (p - q).abs() < 0.6))
}

pub const SIZES: [u32; 4] = [1200, 900, 1280, 1920];
pub const KINDS: [Kind; 2] = [Kind::Table, Kind::Grid];
pub const SCHEMES: [ColorScheme; 2] = [ColorScheme::Light, ColorScheme::Dark];

/// No word is broken or cut: the text of every cell of a single word is as wide as in a very wide window, and not wider than its cell
/// (a word broken per character is narrower, a cut one ends in an ellipsis and is narrower too).
pub fn assert_whole_words(w: &Window, what: &str) {
    let Some(wide) = window(w.kind, 4000, w.scheme) else {
        return;
    };
    let whole = wide.texts();
    for (r, c, width, too_wide) in w.texts() {
        let full = whole
            .iter()
            .find(|(wr, wc, ..)| (*wr, *wc) == (r, c))
            .map_or(0.0, |t| t.2);
        assert!(
            !too_wide,
            "{what}: the text of cell {r}/{c} is wider than its cell"
        );
        // a chosen row is drawn heavier, so wider is fine; narrower is a cut or a break
        assert!(
            width + 1.5 >= full,
            "{what}: the word of cell {r}/{c} is {width} px wide, whole it is {full}"
        );
    }
}

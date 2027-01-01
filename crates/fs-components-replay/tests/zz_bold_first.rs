//! THROW-AWAY (never committed): first frame vs settled frame of Table / Grid / detail-page title.
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]
use std::sync::Arc;
use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_core::row_commands::{ChoosingRows, NoRowEvents};
use fs_components_form::page_scope::{MemoryScope, PageScope};
use fs_components_lists::grid::{Column as GCol, Grid, Row};
use fs_components_core::live::Live;
use fs_components_lists::table::{Table, STYLES};
use fs_components_widgets::detail_page::{page, Field, Section, Sheet};

fn hash(d: &[u8]) -> u64 { let mut h = 1469598103934665603u64; for b in d { h ^= *b as u64; h = h.wrapping_mul(1099511628211); } h }
fn diff(a: &[u8], b: &[u8], w: u32, label: &str) {
    let n = a.iter().zip(b).filter(|(x, y)| x != y).count();
    let mut miny = u32::MAX; let mut maxy = 0; let mut minx = u32::MAX; let mut maxx = 0;
    for (i, (x, y)) in a.chunks(4).zip(b.chunks(4)).enumerate() { if x != y { let (px, py) = (i as u32 % w, i as u32 / w); miny = miny.min(py); maxy = maxy.max(py); minx = minx.min(px); maxx = maxx.max(px);} }
    eprintln!("  PIXELS {label}: differing bytes={n} bbox x{minx}..{maxx} y{miny}..{maxy}  hashA={:x} hashB={:x}", hash(a), hash(b));
}
fn bounds(ui: &Headless, sel: &str) -> Option<(f32, f32, f32, f32)> { let n = ui.find(sel)?; let r = ui.tree().get_absolute_bounds(n)?; Some((r.x, r.y, r.width, r.height)) }
fn dump(ui: &Headless) -> Vec<(String, Option<(f32,f32,f32,f32)>)> {
    let mut v = vec![];
    for r in 0..3 { for c in 0..3 { let s = format!("#rows-cell-{r}-{c}"); v.push((s.clone(), bounds(ui, &s))); } }
    for r in ["a","b","c"] { for c in 0..2 { let s = format!("#g-cell-{r}-{c}"); v.push((s.clone(), bounds(ui, &s))); } }
    v.push((".fs-detail-title-text".into(), bounds(ui, ".fs-detail-title-text")));
    v.push((".fs-table-row-selected".into(), bounds(ui, ".fs-table-row-selected")));
    v
}

fn run(preselect: bool) {
    eprintln!("==== preselect={preselect}");
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(900, 400).expect("ui");
    let css = format!("{}{}{}", STYLES, fs_components_lists::grid::STYLES, fs_components_widgets::styles());
    ui.theme(fs_components_render::host_theme_bundle().with_css(css), ColorScheme::Light);
    let scope = MemoryScope::default();
    if preselect { scope.choose("offers", Some("b")); }
    let live = Live::new();
    let sc = scope.clone();
    ui.mount(move |_| {
        let sc = sc.clone();
        let t = live.view("t", move || {
            let keys: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
            let rows = vec![vec!["Alpha".to_owned(), "1.0".into(), "freesynergy-installer 0.0.4".into()], vec!["Beta".into(), "2.0".into(), "x".into()], vec!["Gamma".into(), "3.0".into(), "y".into()]];
            let ev = Arc::new(ChoosingRows::new(Arc::new(sc.clone()), "offers", Arc::new(NoRowEvents)));
            div().w(500.0).child(Table::new(vec![GCol::new("n","Name"), GCol::new("v","Version"), GCol::new("s","Source")], rows).fitted_to(500.0).id("rows").rows_of(keys, ev, Live::new()).build())
        });
        let g = Grid::new(vec![GCol::new("n","Name"), GCol::new("v","Ver")], &[Row::new("a", vec!["Alpha".into(),"1".into()]), Row::new("b", vec!["Beta".into(),"2".into()]), Row::new("c", vec!["Gamma".into(),"3".into()])]).id("g").build();
        let sheet = Sheet::new("Amara Okafor", vec![Section::new("Sec", vec![Field::new("Mail", "a@b.c")])]);
        let pg = page(&sheet, "p", "", &|_, _| Vec::new());
        div().flex_row().child(t).child(div().w(200.0).child(g)).child(div().w(200.0).child(pg))
    });
    // FIRST frame: mount() ran frame(0) once; nothing else.
    let s1 = ui.snapshot().expect("snap1"); let d1 = dump(&ui);
    ui.move_to(850.0, 380.0); // one pointer move event, no settle
    let s2 = ui.snapshot().expect("snap2"); let d2 = dump(&ui);
    ui.settle();
    let s3 = ui.snapshot().expect("snap3"); let d3 = dump(&ui);
    diff(&s1.data, &s2.data, s1.width, "first vs after-one-move(1 frame)");
    diff(&s1.data, &s3.data, s1.width, "first vs settled");
    diff(&s2.data, &s3.data, s1.width, "after-move vs settled");
    for i in 0..d1.len() { if d1[i].1 != d2[i].1 || d1[i].1 != d3[i].1 { eprintln!("  BOUNDS differ {}: first={:?} move={:?} settled={:?}", d1[i].0, d1[i].1, d2[i].1, d3[i].1); } }
    for (n,b) in &d1 { eprintln!("  first {n} = {b:?}"); }
    if std::env::var("SAVE").is_ok() { for (n, s) in [("first", &s1), ("settled", &s3)] { let p = format!("/srv/FreeSynergy/.scratch/c14/bold/bold-{preselect}-{n}.rgba"); std::fs::write(p, &s.data).ok(); } }
}
#[test]
fn first_frame() { if !Headless::available() { eprintln!("skip"); return; } run(false); run(true); }

//! THROW-AWAY repro (never committed): click a Table row, then move the pointer; is `.fs-table-row-selected` still there?
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]
use std::sync::Arc;
static W: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(560);
use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_core::row_commands::{ChoosingRows, NoRowEvents};
use fs_components_form::page_scope::MemoryScope;
use fs_components_lists::grid::Column;
use fs_components_core::live::Live;
use fs_components_lists::table::{Table, STYLES};

#[test]
fn click_then_move() {
    if !Headless::available() { eprintln!("no GPU adapter: skipped"); return; }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(600, 400).expect("ui");
    ui.theme(fs_components_render::host_theme_bundle().with_css(STYLES.to_owned()), ColorScheme::Light);
    let scope = MemoryScope::default();
    let live = Live::new();
    let sc = scope.clone();
    ui.mount(move |_| {
        let sc = sc.clone();
        div().child(live.view("t", move || {
            let keys: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
            let rows = vec![vec!["Alpha".to_owned()], vec!["Beta".to_owned()], vec!["Gamma".to_owned()]];
            let ev = Arc::new(ChoosingRows::new(Arc::new(sc.clone()), "offers", Arc::new(NoRowEvents)));
            let w = W.load(std::sync::atomic::Ordering::SeqCst) as f32;
            div().w(w).child(Table::new(vec![Column::new("n", "Name"), Column::new("v", "Version")], rows.into_iter().map(|mut r| {r.push("freesynergy-installer 0.0.4".to_owned()); r}).collect()).fitted_to(w).id("rows").rows_of(keys, ev, live).build())
        }))
    });
    ui.settle();
    eprintln!("start selected: {}", ui.find(".fs-table-row-selected").is_some());
    ui.click("#rows-row-1");
    ui.settle();
    eprintln!("after click selected: {} (scope={:?})", ui.find(".fs-table-row-selected").is_some(), scope_chosen(&scope));
    ui.move_to(5.0, 390.0);
    ui.settle();
    eprintln!("after move selected: {}", ui.find(".fs-table-row-selected").is_some());
    let b = |ui: &Headless, id: &str| { let n = ui.find(id).expect(id); let r = ui.tree().get_absolute_bounds(n).unwrap(); (r.x, r.y, r.width, r.height) };
    eprintln!("cell00 before narrow {:?} row1 {:?}", b(&ui, "#rows-cell-1-0"), b(&ui, "#rows-row-1"));
    W.store(300, std::sync::atomic::Ordering::SeqCst);
    ui.resize(610, 400); ui.settle();
    eprintln!("after outer rebuild selected {} cell {:?} row {:?}", ui.find(".fs-table-row-selected").is_some(), b(&ui, "#rows-cell-1-0"), b(&ui, "#rows-row-1"));
    ui.move_to(7.0, 380.0); ui.settle();
    eprintln!("after move selected {} cell {:?} row {:?}", ui.find(".fs-table-row-selected").is_some(), b(&ui, "#rows-cell-1-0"), b(&ui, "#rows-row-1"));
    for r in [0usize,1] { for c in 0..3 { let id=format!("#rows-cell-{r}-{c} .fs-table-cell-text"); match ui.find(&id) { Some(n)=>{let t=ui.tree().get_absolute_bounds(n).unwrap(); let cell=b(&ui,&format!("#rows-cell-{r}-{c}")); eprintln!("row{r} col{c} text w={} h={} cell w={} h={}", t.width,t.height,cell.2,cell.3);} None=>eprintln!("no text node {id}")} } }
    ui.hover("#rows-row-2");
    ui.settle();
    eprintln!("after hover other row selected: {}", ui.find(".fs-table-row-selected").is_some());
}
fn scope_chosen(s: &MemoryScope) -> Option<String> { use fs_components_form::page_scope::PageScope; s.chosen("offers") }

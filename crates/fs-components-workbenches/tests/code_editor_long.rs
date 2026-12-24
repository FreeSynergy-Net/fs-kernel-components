//! A very long text in the code editor (checklist 14.12, Blinc 3.5): the editor builds only the rows near its view, so a text of many
//! thousand lines opens without a pause, and scroll, selection and the minimap still work.
//!
//! Tests: the real `SourceEditor` laid out as the layouts do it (editor and minimap side by side), no window and no graphics: the number
//! of built nodes does not grow with the text, the time to open and to lay out has a generous ceiling (a debug build on a busy machine),
//! the view scrolls to the end, the middle and the top (the cursor is put there, as typing and search do), a selection of the whole text is read at once, and the minimap is built for every line.
//! `FS_LONG_LINES` raises the number of lines (default 20 000).

use std::time::{Duration, Instant};

mod common;

use std::sync::Arc;

use blinc_layout::prelude::*;
use common::Fake;
use fs_components_workbenches::{Picture, SourceEditor, snapshot};

const SIZE: (f32, f32) = (900.0, 600.0);

fn lines() -> usize {
    std::env::var("FS_LONG_LINES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000)
}

fn init() {
    // one small picture first: it starts the context state of Blinc the widgets need (no graphics needed, as in `page_scroll.rs`)
    let tmp = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fs-long-{}.png", std::process::id()));
    let _ = snapshot(Picture::new(Arc::new(Fake), 200, 100), &tmp);
    let _ = std::fs::remove_file(&tmp);
    fs_components_render::init_host_theme();
    blinc_core::reactive::set_stateful_deps_notifier(|ids| {
        blinc_layout::check_stateful_deps(ids);
    });
}

/// An editor with `n` lines of text (each one a little different, so no line is empty and none is the same as the next).
fn editor(n: usize) -> SourceEditor {
    let editor = SourceEditor::new();
    {
        let mut data = editor.state().lock().expect("the state");
        data.lines = (0..n)
            .map(|i| {
                format!(
                    "line {i}: the quick brown fox jumps over the lazy dog {}",
                    i * 7
                )
            })
            .collect();
    }
    editor
}

/// The layout of the editor next to its minimap, as the code editor view puts them.
fn tree_of(editor: &SourceEditor) -> RenderTree {
    let (w, h) = SIZE;
    let row = div()
        .w(w)
        .h(h)
        .flex_row()
        .child(div().w(w - 80.0).h(h).child(editor.widget()))
        .child(div().w(80.0).h(h).child(editor.minimap()));
    let mut tree = RenderTree::from_element(&row);
    tree.compute_layout(w, h);
    tree
}

fn offset(editor: &SourceEditor) -> f32 {
    let data = editor.state().lock().expect("the state");
    let physics = data.scroll_physics.lock().expect("the physics");
    -physics.offset_y
}

/// Put the cursor on `line` and scroll it into view, as typing, the arrow keys and a search do; the tree is laid out again after.
fn go_to(editor: &SourceEditor, tree: &mut RenderTree, line: usize) -> Duration {
    let started = Instant::now();
    {
        let mut data = editor.state().lock().expect("the state");
        data.cursor.line = line;
        data.cursor.column = 0;
        data.ensure_cursor_visible();
    }
    tree.compute_layout(SIZE.0, SIZE.1);
    started.elapsed()
}

/// A ceiling for a step that must not scale with the text: generous, because the tests run in a debug build next to other builds.
fn ceiling() -> Duration {
    Duration::from_secs(
        std::env::var("FS_LONG_SECONDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10),
    )
}

#[test]
fn a_long_text_builds_only_the_rows_near_its_view_and_opens_without_a_pause() {
    init();
    let long = lines();
    let started = Instant::now();
    let tree = tree_of(&editor(long));
    let took = started.elapsed();
    let nodes = tree.iter_nodes().count();
    eprintln!("{long} lines: {nodes} nodes, opened and laid out in {took:?}");
    let short = tree_of(&editor(50)).iter_nodes().count();
    assert!(
        nodes < short + 2_000,
        "{nodes} nodes for {long} lines against {short} for 50: the rows are not limited to the view"
    );
    assert!(took < ceiling(), "{long} lines took {took:?} to open");
}

#[test]
fn the_view_scrolls_a_long_text_to_its_end_and_back() {
    init();
    let long = lines();
    let editor = editor(long);
    let mut tree = tree_of(&editor);
    assert!(offset(&editor).abs() < 0.5, "the text starts at the top");
    let down = go_to(&editor, &mut tree, long - 1);
    let end = offset(&editor);
    let row = 17.0; // about the height of a row: the text is far taller than this
    assert!(
        end > f32::from(u16::try_from(long / 100).unwrap_or(u16::MAX)) * 100.0 * row * 0.5,
        "the cursor on the last line scrolled the text only {end}"
    );
    let mid = go_to(&editor, &mut tree, long / 2);
    let middle = offset(&editor);
    assert!(
        middle < end && middle > 0.0,
        "the middle is between the top and the end ({middle}, {end})"
    );
    let up = go_to(&editor, &mut tree, 0);
    let top = offset(&editor);
    assert!(
        top < 100.0,
        "back at the top (the padding above the first row), not {top}"
    );
    eprintln!("scroll to the end {down:?}, to the middle {mid:?}, to the top {up:?}");
    for took in [down, mid, up] {
        assert!(took < ceiling(), "a jump in {long} lines took {took:?}");
    }
}

#[test]
fn a_selection_of_the_whole_long_text_is_read_at_once_and_the_view_is_built_again() {
    init();
    let long = lines();
    let editor = editor(long);
    let mut tree = tree_of(&editor);
    let started = Instant::now();
    let selected = {
        let mut data = editor.state().lock().expect("the state");
        data.select_all();
        data.selected_text().expect("a selection")
    };
    assert_eq!(selected.lines().count(), long, "every line is selected");
    let (w, h) = SIZE;
    tree.compute_layout(w, h);
    let took = started.elapsed();
    eprintln!("select all of {long} lines and lay out again: {took:?}");
    assert!(took < ceiling(), "select all took {took:?}");
    // the selection still holds after a scroll to the end
    let _ = go_to(&editor, &mut tree, long - 1);
    let data = editor.state().lock().expect("the state");
    assert!(
        data.selection_start.is_some(),
        "the selection survives a scroll"
    );
}

#[test]
fn the_minimap_is_built_for_a_long_text_in_a_bounded_time() {
    init();
    let long = lines();
    let editor = editor(long);
    let started = Instant::now();
    let tree = RenderTree::from_element(&editor.minimap());
    let took = started.elapsed();
    eprintln!(
        "minimap of {long} lines: {} nodes in {took:?}",
        tree.iter_nodes().count()
    );
    assert!(
        took < ceiling(),
        "the minimap of {long} lines took {took:?}"
    );
}

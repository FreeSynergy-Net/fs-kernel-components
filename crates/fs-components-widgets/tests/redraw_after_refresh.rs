//! The drawn rows of `grid`, `tree` and `tile-grid` stay the live ones when the host reads its data again: a double click on
//! a row must not leave a list that draws into an area nobody sees (the empty list of the released programs).
//!
//! Tests: a window without a window (`blinc_recorder::Headless`: the window's build, incremental update and frames). The host
//! is the one of the pages: every build refreshes the kept view and builds it again, mostly with the same records, so the
//! window keeps the elements it has drawn. Needs a graphics adapter; without one the test says so and passes.
//!
//! Mutants (each must turn a test red):
//! - the grid or tree view draws the new rows through their own `Live` -> `the_drawn_rows_follow_a_refresh_before_the_window_builds_again`
//! - the new grid does not share the state of the drawn one            -> `a_drawn_cell_still_moves_the_cursor_after_a_refresh`
//!
//! Not reproduced here: the list that is EMPTY after a double click (seen in released programs). This window rebinds a drawn
//! area where the desktop window did not; the first test pins the cause (a new live area that nothing on screen shows).

#[allow(dead_code)] // the rig of the list tests: this binary reads only the view
mod record_rig;

use std::sync::Arc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use blinc_core::BlincContextState;
use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_core::form_view::prelude::BlincFormView;
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::key::Key;
use fs_components_form::load_state::Load;
use fs_components_lists::{grid, tree_view};
use fs_components_widgets::tile_grid;
use record_rig::{Rig, rig_over};

/// One window at a time: Blinc keeps its state in process-wide singletons. Not the harness of `common`: that one sets up the
/// reactive state itself, and the window's own rebuild request would then go nowhere.
fn serial() -> MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    fs_components_widgets::live::set_min_gap_ms(0); // every refresh draws
    guard
}

fn input() -> FormInput {
    input_of(&["a", "b"])
}

fn input_of(keys: &[&str]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: keys
            .iter()
            .map(|k| FormRow::of(k, &[("label", &format!("Person {k}"))]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The window over `view`, and the host's handle on the mounted view; `None` without a graphics adapter.
fn window(view: &dyn BlincFormView) -> Option<(Headless, Arc<Rig>)> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    let rig = Arc::new(rig_over(view, false, input()));
    let drawn = Arc::clone(&rig);
    let mut ui = Headless::new(600, 400).expect("a surface");
    ui.theme(
        fs_components_render::host_theme_bundle(),
        ColorScheme::Light,
    );
    ui.mount(move |_| {
        drawn.mounted.refresh(input());
        div().child(drawn.mounted.build(600.0, 300.0))
    });
    ui.settle();
    Some((ui, rig))
}

/// The host asks the window to build again, as after every answer of its program.
fn rebuild(ui: &mut Headless) {
    BlincContextState::get().request_rebuild();
    ui.settle();
}

/// The element the cursor mark is on is the element `id`.
fn cursor_on(ui: &Headless, mark: &str, id: &str, when: &str) {
    let want = ui.find(&format!("#{id}"));
    assert!(want.is_some(), "{id} is drawn {when}");
    assert_eq!(ui.find(mark), want, "the cursor is on {id} {when}");
}

/// A block: the drawn things of the records `a` and `b`, the class of the cursor mark.
struct Block {
    view: Box<dyn BlincFormView>,
    ids: [&'static str; 2],
    mark: &'static str,
}

fn blocks() -> [Block; 3] {
    [
        Block {
            view: Box::new(grid::form_view::View),
            ids: ["rows-cell-a-label", "rows-cell-b-label"],
            mark: ".fs-grid-cell-current",
        },
        Block {
            view: Box::new(tree_view::form_view::View),
            ids: ["rows-row-a", "rows-row-b"],
            mark: ".fs-treeitem-current",
        },
        Block {
            view: Box::new(tile_grid::form_view::View),
            ids: ["tiles-cell-r0-c0", "tiles-cell-r0-c1"],
            mark: ".fs-grid-cell-current",
        },
    ]
}

#[test]
fn the_drawn_rows_follow_a_refresh_before_the_window_builds_again() {
    let _g = serial();
    // the grid and the tree draw their own new rows; the tiles draw theirs at the next build (the other test)
    for block in blocks().into_iter().take(2) {
        let name = block.view.widget();
        let Some((mut ui, rig)) = window(block.view.as_ref()) else {
            return;
        };
        ui.click(&format!("#{}", block.ids[1])).settle();
        rig.mounted.refresh(input_of(&["a", "b", "c"]));
        assert!(rig.mounted.key(Key::Down), "{name}: on to c");
        ui.settle();
        let third = block.ids[1].replace("-b", "-c");
        cursor_on(&ui, block.mark, &third, &format!("({name}, key)"));
        assert!(rig.mounted.key(Key::Up), "{name}: back to b");
        ui.settle();
        cursor_on(&ui, block.mark, block.ids[1], &format!("({name}, key)"));
    }
}

#[test]
fn a_drawn_cell_still_moves_the_cursor_after_a_refresh() {
    let _g = serial();
    for block in blocks() {
        let name = block.view.widget();
        let Some((mut ui, _)) = window(block.view.as_ref()) else {
            return;
        };
        ui.click(&format!("#{}", block.ids[1])).settle();
        rebuild(&mut ui);
        for at in [0, 1, 0] {
            ui.click(&format!("#{}", block.ids[at])).settle();
            cursor_on(&ui, block.mark, block.ids[at], &format!("({name}, click)"));
        }
    }
}

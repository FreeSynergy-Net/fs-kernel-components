//! The kit rows of the tiles (H-2 W7): everything of the list holds for the kind (capabilities on both mount paths, renew,
//! states), the declared `has` equals the handle, the keyboard moves over rows of tiles (up and down by a row, wrap, clamp, a short
//! last row) and the aim survives a switch of the component.
//!
//! Pattern: Object Mother (see `common`).

mod common;

use fs_components_core::flat::Widget;
use fs_components_form::capability::{Capabilities, Done, Listing, Told};
use fs_components_form::component::{
    ItemKey, ViewState, check_capabilities, check_renew, check_states, check_switch,
};
use fs_components_form::focus_shape::{Columns, FocusShape, Wrap};
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::state::StateName;
use fs_components_lists::list::{List, ListComponent, ListModel};
use fs_components_lists::tiles::{MountedTiles, Tiles, TilesComponent};

use fs_kernel_types::contract_name::CheckedName;

use common::*;

fn tiles() -> TilesComponent {
    TilesComponent::of(&block_named("tile-grid")).expect("the entry")
}

fn mounted(words: &[&str]) -> Box<dyn MountedTiles<ListModel>> {
    tiles().mount_tiles(model(words), ctx())
}

const SEVEN: [&str; 7] = ["a", "b", "c", "d", "e", "f", "g"];

fn columns(count: usize) -> Columns {
    Columns::of(count).expect("not zero")
}

fn press(handle: &dyn MountedTiles<ListModel>, key: Key) -> Option<ItemKey> {
    let _ = handle.key(KeyEvent::new(key));
    handle.many().current()
}

fn press_ctrl(handle: &dyn MountedTiles<ListModel>, key: Key) -> Option<ItemKey> {
    let mut event = KeyEvent::new(key);
    event.ctrl = true;
    let _ = handle.key(event);
    handle.many().current()
}

fn at(handle: &dyn MountedTiles<ListModel>, word: &str) {
    let _ = handle.many().focus(&key(word));
}

#[test]
fn the_block_tile_grid_extends_the_list_and_declares_what_the_handle_reports() {
    let declared: Vec<String> = tiles()
        .declares()
        .iter()
        .map(|k| k.as_str().to_owned())
        .collect();
    assert_eq!(declared, ["shows-many", "pages"]);
    let list = ListComponent::of(&block()).expect("the entry");
    assert_eq!(declared.len(), list.declares().len());
    let reported: Vec<String> = mounted(&["a"])
        .capabilities()
        .names()
        .iter()
        .map(|n| n.as_str().to_owned())
        .collect();
    assert_eq!(declared, reported);
}

#[test]
fn k_tiles_1_every_mount_path_reports_exactly_shows_many_and_pages() {
    let by_tiles = mounted(&["a", "b"]);
    let by_list = tiles().mount_list(model(&["a", "b"]), ctx());
    let by_model = tiles().mount_model(model(&["a", "b"]), ctx());
    let two = Capabilities::NONE
        .with_shows_many(&*by_tiles)
        .with_pages(&*by_tiles);
    assert_eq!(check_capabilities(&*by_tiles, &two), []);
    assert_eq!(
        by_tiles.capabilities().names(),
        by_list.capabilities().names()
    );
    assert_eq!(
        by_tiles.capabilities().names(),
        by_model.capabilities().names()
    );
}

#[test]
fn k_tiles_2_renew_keeps_current_and_selection_and_the_states_hold() {
    let handle = mounted(&["a", "b", "c"]);
    let keys = |words: &[&str]| Listing::new(words.iter().map(|w| key(w)).collect());
    assert_eq!(
        check_renew(&*handle, &keys(&["a", "b", "c"]), &keys(&["b", "c", "d"])),
        []
    );
    let words = "default hover focus cursor pressed selected current checked expanded collapsed disabled unsupported \
                 busy invalid required readonly open editing locked hidden invisible withheld";
    let listed: Vec<StateName> = words
        .split_whitespace()
        .map(|w| StateName::parse(w).expect("word"))
        .collect();
    assert_eq!(check_states(&*handle, &listed), []);
}

#[test]
fn k_tiles_3_a_switch_carries_selection_and_the_aim() {
    let first = mounted(&SEVEN);
    let _ = first.arrange(columns(3));
    let _ = first.many().select(&key("b"));
    // right, then down: the aim is column 1 on row 1
    let _ = press(&*first, Key::Right);
    assert!(
        first
            .parked()
            .0
            .iter()
            .any(|(k, _)| k.as_str() == "focus-aim")
    );
    let other = tiles().mount_list(model(&SEVEN), ctx());
    let back = mounted(&SEVEN);
    assert_eq!(check_switch(&*first, &*other, &*back), []);
    assert_eq!(back.many().selected().0, [key("b")]);
}

#[test]
fn row_1_down_and_up_move_by_a_row_and_keep_the_column() {
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    at(&*handle, "b");
    assert_eq!(press(&*handle, Key::Down), Some(key("e")));
    assert_eq!(press(&*handle, Key::Up), Some(key("b")));
}

#[test]
fn row_2_a_short_last_row_is_met_by_its_last_tile_and_the_aim_comes_back() {
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    at(&*handle, "c");
    // rows: abc / def / g
    assert_eq!(press(&*handle, Key::Down), Some(key("f")));
    assert_eq!(press(&*handle, Key::Down), Some(key("g")));
    assert_eq!(press(&*handle, Key::Up), Some(key("f")));
    assert_eq!(press(&*handle, Key::Up), Some(key("c")));
}

#[test]
fn row_3_at_the_end_the_keyboard_stops_and_a_wrapping_shape_goes_round() {
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    at(&*handle, "a");
    assert_eq!(press(&*handle, Key::Up), Some(key("a")), "clamp at the top");
    at(&*handle, "g");
    assert_eq!(
        press(&*handle, Key::Down),
        Some(key("g")),
        "clamp at the bottom"
    );
    assert_eq!(
        press(&*handle, Key::Right),
        Some(key("g")),
        "clamp at the end"
    );
    let round = FocusShape::new(Wrap::Around);
    let _ = round.arrange(columns(3));
    let down = KeyEvent::new(Key::Down);
    let up = KeyEvent::new(Key::Up);
    assert_eq!(round.go(7, Some(6), down), Some(0), "g wraps down to a");
    assert_eq!(
        round.go(7, Some(1), up),
        Some(6),
        "b wraps up to the short last row, met by g"
    );
    assert_eq!(round.go(7, Some(0), up), Some(6), "a wraps up to g");
    assert_eq!(round.go(7, Some(6), KeyEvent::new(Key::Right)), Some(0));
}

#[test]
fn row_4_left_and_right_go_by_one_and_home_and_end_by_row_or_with_control_by_all() {
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    at(&*handle, "b");
    assert_eq!(press(&*handle, Key::Right), Some(key("c")));
    assert_eq!(
        press(&*handle, Key::Right),
        Some(key("d")),
        "the row goes on"
    );
    assert_eq!(press(&*handle, Key::Left), Some(key("c")));
    assert_eq!(press(&*handle, Key::Home), Some(key("a")));
    assert_eq!(press(&*handle, Key::End), Some(key("c")));
    at(&*handle, "e");
    assert_eq!(press(&*handle, Key::Home), Some(key("d")));
    assert_eq!(press(&*handle, Key::End), Some(key("f")));
    assert_eq!(press_ctrl(&*handle, Key::Home), Some(key("a")));
    assert_eq!(press_ctrl(&*handle, Key::End), Some(key("g")));
}

#[test]
fn row_5_a_keyboard_that_stands_nowhere_starts_at_the_first_or_the_last_and_one_per_row_is_a_list()
{
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    assert_eq!(press(&*handle, Key::Down), Some(key("a")));
    let other = mounted(&SEVEN);
    assert_eq!(press(&*other, Key::Up), Some(key("g")));
    // without `arrange` the tiles are one to a row: down is the next item
    let plain = mounted(&SEVEN);
    at(&*plain, "b");
    assert_eq!(press(&*plain, Key::Down), Some(key("c")));
    // other keys are the list's: Space selects the current
    let _ = press(&*plain, Key::Space);
    assert_eq!(plain.many().selected().0, [key("c")]);
}

#[test]
fn row_6_the_aim_of_a_click_is_its_own_column_and_the_parked_aim_is_typed() {
    let handle = mounted(&SEVEN);
    let _ = handle.arrange(columns(3));
    at(&*handle, "c");
    let _ = press(&*handle, Key::Down); // f, aim column 2
    at(&*handle, "d"); // a click in column 0
    assert_eq!(
        press(&*handle, Key::Down),
        Some(key("g")),
        "g is the short row's only tile"
    );
    assert_eq!(
        press(&*handle, Key::Up),
        Some(key("d")),
        "the click's column, not the old aim"
    );
    assert_eq!(
        handle
            .parked()
            .0
            .iter()
            .filter(|(k, _)| k.as_str() == "focus-aim")
            .count(),
        0,
        "column 0 is nothing to keep"
    );
    assert_eq!(handle.unpark(&ViewState::EMPTY), Told::Yes(Done::Unchanged));
    assert!(Columns::of(0).is_none());
}

#[test]
fn row_7_an_aim_wider_than_the_rows_is_clamped_after_arrange_and_after_take_over() {
    // 6 columns, aim at column 5, then the room narrows to 3 columns: down from 5 lands in the next row
    let shape = FocusShape::new(Wrap::Stop);
    let _ = shape.arrange(columns(6));
    assert_eq!(shape.go(18, Some(4), KeyEvent::new(Key::Right)), Some(5));
    let _ = shape.arrange(columns(3));
    assert_eq!(shape.go(18, Some(5), KeyEvent::new(Key::Down)), Some(8));
    // a parked aim of 5 taken by a shape of 3 columns (arranged before and after the take over)
    for arranged_first in [true, false] {
        let taker = FocusShape::new(Wrap::Stop);
        if arranged_first {
            let _ = taker.arrange(columns(3));
        }
        let _ = taker.take_over(&shape_with_aim_five());
        let _ = taker.arrange(columns(3));
        assert_eq!(taker.go(18, Some(0), KeyEvent::new(Key::Down)), Some(5));
    }
}

fn shape_with_aim_five() -> ViewState {
    let wide = FocusShape::new(Wrap::Stop);
    let _ = wide.arrange(columns(6));
    let _ = wide.go(18, Some(4), KeyEvent::new(Key::Right));
    wide.keep()
}

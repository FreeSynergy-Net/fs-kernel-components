//! The kit rows of the table (H-2 W5): everything of the list holds for the kind (capabilities on both mount paths, renew,
//! states), the declared `has` equals the handle, and the width of a column survives a switch of the component.
//!
//! Pattern: Object Mother (see `common`).

mod common;

use fs_components_core::flat::Widget;
use fs_components_form::capability::{Capabilities, Done, Listing, Told};
use fs_components_form::component::{check_capabilities, check_renew, check_states, check_switch};
use fs_components_form::state::StateName;
use fs_components_lists::list::{List, ListComponent, ListModel};
use fs_components_lists::table::kind::{ColumnWidth, MountedTable, Table, TableComponent};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::PartName;

use common::*;

fn table() -> TableComponent {
    TableComponent::of(&block_named("table")).expect("the entry")
}

fn mounted(words: &[&str]) -> Box<dyn MountedTable<ListModel>> {
    table().mount_table(model(words), ctx())
}

fn the_two(handle: &dyn MountedTable<ListModel>) -> Capabilities<'_> {
    Capabilities::NONE
        .with_shows_many(handle)
        .with_pages(handle)
}

fn title() -> PartName {
    PartName::parse("title").expect("a part")
}

fn width(pixels: u16) -> ColumnWidth {
    ColumnWidth::of(pixels).expect("not zero")
}

#[test]
fn the_block_table_extends_the_list_and_declares_the_same_capabilities() {
    let declared = |has: &[fs_kernel_types::KindKey]| -> Vec<String> {
        has.iter().map(|k| k.as_str().to_owned()).collect()
    };
    let list = ListComponent::of(&block()).expect("the entry");
    assert_eq!(declared(table().declares()), declared(list.declares()));
    let handle = mounted(&["a"]);
    let reported: Vec<String> = handle
        .capabilities()
        .names()
        .iter()
        .map(|n| n.as_str().to_owned())
        .collect();
    assert_eq!(declared(table().declares()), reported);
}

#[test]
fn k_table_1_every_mount_path_reports_exactly_shows_many_and_pages() {
    let by_table = mounted(&["a", "b"]);
    let by_list = table().mount_list(model(&["a", "b"]), ctx());
    let by_model = table().mount_model(model(&["a", "b"]), ctx());
    assert_eq!(check_capabilities(&*by_table, &the_two(&*by_table)), []);
    assert_eq!(
        by_table.capabilities().names(),
        by_list.capabilities().names()
    );
    assert_eq!(
        by_table.capabilities().names(),
        by_model.capabilities().names()
    );
}

#[test]
fn k_table_2_renew_keeps_current_and_selection_and_the_states_hold() {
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
fn k_table_3_a_switch_carries_selection_and_the_parked_column_width() {
    let first = mounted(&["a", "b", "c"]);
    let _ = first.select(&key("b"));
    assert_eq!(first.widen(&title(), width(120)), Told::Yes(Done::Changed));
    let other = table().mount_list(model(&["a", "b", "c"]), ctx());
    let back = mounted(&["a", "b", "c"]);
    assert_eq!(check_switch(&*first, &*other, &*back), []);
    assert_eq!(back.widths().of(&title()), Some(width(120)));
    assert_eq!(back.many().selected().0, [key("b")]);
}

#[test]
fn the_parked_width_is_typed_state_and_a_width_set_twice_is_unchanged() {
    let handle = mounted(&["a"]);
    assert_eq!(
        handle.parked(),
        fs_components_form::component::ViewState::EMPTY
    );
    let _ = handle.widen(&title(), width(80));
    assert_eq!(
        handle.widen(&title(), width(80)),
        Told::Yes(Done::Unchanged)
    );
    let parked = handle.parked();
    assert_eq!(parked.0.len(), 1);
    assert_eq!(parked.0[0].0.as_str(), "column-width-title");
    assert_eq!(parked.0[0].1.as_str(), "80");
    assert!(ColumnWidth::of(0).is_none());
}

#[test]
fn a_component_without_widths_leaves_the_widths_alone() {
    let handle = mounted(&["a"]);
    let _ = handle.widen(&title(), width(90));
    let empty = fs_components_form::component::ViewState::EMPTY;
    assert_eq!(handle.unpark(&empty), Told::Yes(Done::Unchanged));
    assert_eq!(handle.widths().of(&title()), Some(width(90)));
}

//! While a column sort is active the manual order (drag) is locked with a reason; without a sort it moves as before.
//!
//! Pattern: Object Mother (see `kit_support`).

#![allow(dead_code)]

mod kit_support;

use std::sync::Arc;

use fs_components_form::capability::{Destination, Listing, Order, Told};
use fs_components_form::sorting::{ColumnKey, Sorting, order_locked};
use fs_kernel_types::contract_name::CheckedName;
use kit_support::data::item;
use kit_support::ports::Taken;

fn dest() -> Destination {
    Destination {
        group: None,
        lane: None,
        before: Some(item("b")),
    }
}

#[test]
fn a_sorted_set_cannot_be_moved_by_hand_and_an_unsorted_one_can() {
    let sorting = Arc::new(Sorting::new());
    let sink = Arc::new(Taken::default());
    let order = Order::new(sink.clone()).locked_while_sorted(sorting.clone());
    let _ = order.renew(&Listing::new(vec![item("a"), item("b")]));

    assert!(
        matches!(order.lift(&item("a")), Told::Yes(_)),
        "unsorted: carried"
    );
    let _ = order.cancel();

    let _ = sorting.press(&ColumnKey::parse("name").expect("a key"));
    assert_eq!(order.lift(&item("a")), Told::No(order_locked()));
    assert_eq!(
        order.put(&dest()),
        Told::No(order_locked()),
        "a drop is refused too"
    );
    assert!(sink.0.lock().expect("lock").is_empty(), "nothing was sent");

    // the sort ends (third press): the order is free again
    let _ = sorting.press(&ColumnKey::parse("name").expect("a key"));
    let _ = sorting.press(&ColumnKey::parse("name").expect("a key"));
    assert!(sorting.current().is_none());
    assert!(matches!(order.lift(&item("a")), Told::Yes(_)));
}

#[test]
fn the_refusal_word_is_the_data_file() {
    let reason = order_locked();
    assert!(format!("{reason:?}").contains("sorted-by-column"));
}

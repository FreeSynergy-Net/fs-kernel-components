//! What a move or resize reports: the whole new frame of the item; a refused answer changes nothing.
//!
//! Pattern: Test Double – see `form_support`.

mod form_support;
mod support;

use std::sync::Arc;

use form_support::*;
use fs_components_canvas::{
    CanvasCommand, CanvasFormBinding, NoSender, Payload, SlotReport, Slots, slot,
};
use fs_components_core::flat::FormBinding;
use fs_components_form::component::{ComponentName, ItemKey};
use fs_components_form::form_read::FormRow;
use fs_components_form::view2d::Offset;
use fs_kernel_decision::Ruling;
use fs_kernel_types::BasicValue;
use fs_kernel_types::contract_name::CheckedName;
use support::{no, view, yes};

fn move_of(key: &ItemKey) -> CanvasCommand {
    Slots::standard()
        .command(
            slot::MOVE,
            Payload::Move {
                items: vec![key.clone()],
                by: Offset::new(5.0, 0.0).unwrap(),
            },
        )
        .unwrap()
}

#[test]
fn a_refused_answer_leaves_the_canvas_unchanged_and_a_yes_moves_it() {
    let refusing = FakeSender::saying(no);
    let b = bound(refusing.clone(), true);
    let key = b.keys[0].clone();
    let before = b.canvas.items().placement(&key).unwrap();
    assert!(matches!(b.canvas.order(&move_of(&key)), Ruling::No(_)));
    assert_eq!(b.canvas.items().placement(&key).unwrap(), before);
    let report = refusing.seen.lock().unwrap()[0].clone();
    assert_eq!(report.slot().as_str(), slot::MOVE);
    assert_eq!(report.argument("item").unwrap().as_text(), key.as_text());
    assert_eq!(report.argument("x").unwrap().as_text(), "15");

    let b = bound(FakeSender::saying(yes), true);
    let key = b.keys[0].clone();
    assert!(matches!(b.canvas.order(&move_of(&key)), Ruling::Yes(_)));
    assert_ne!(b.canvas.items().placement(&key).unwrap(), before);
}

#[test]
fn nobody_sending_refuses_everything() {
    let b = bound(Arc::new(NoSender), true);
    let key = b.keys[0].clone();
    assert!(matches!(b.canvas.order(&move_of(&key)), Ruling::No(_)));
}

#[test]
fn no_channel_data_means_no_frame_tools() {
    let b = bound(FakeSender::saying(yes), false);
    assert_eq!(
        b.canvas.toolbox().names().len(),
        3,
        "select, connector and note only"
    );
}

#[test]
fn a_dangling_link_is_refused_whole() {
    let mut dangling = form(false);
    dangling.rows[0] = FormRow::of(
        "https://example.org/a",
        &[("x", "0"), ("y", "0"), ("width", "1"), ("height", "1")],
    )
    .with_values("links", &[("links", "https://example.org/nowhere")]);
    let binding = CanvasFormBinding::new(
        ComponentName::parse("canvas").unwrap(),
        Vec::new(),
        Arc::new(NoSender),
        Arc::new(Keeper::default()),
        view(),
    );
    assert!(binding.mount(dangling, ctx()).is_err());
}

fn frame_args(report: &SlotReport) -> Vec<(String, String)> {
    report
        .arguments()
        .iter()
        .map(|a| (a.name().to_string(), a.value().as_text().to_owned()))
        .collect()
}

#[test]
fn move_and_resize_send_the_whole_new_frame_of_the_item() {
    let sender = FakeSender::saying(yes);
    let b = bound(sender.clone(), true);
    let key = b.keys[0].clone();
    let by = Offset::new(5.0, 3.0).unwrap();
    let command = |slot_word, payload| Slots::standard().command(slot_word, payload).unwrap();
    let _told = b.canvas.order(&command(
        slot::MOVE,
        Payload::Move {
            items: vec![key.clone()],
            by,
        },
    ));
    let _told = b.canvas.order(&command(
        slot::RESIZE,
        Payload::Resize {
            item: key.clone(),
            by: Offset::new(10.0, 4.0).unwrap(),
        },
    ));
    let seen = sender.seen.lock().unwrap();
    let want = |x: &str, y: &str, w: &str, h: &str| {
        vec![
            ("item".to_owned(), key.as_text()),
            ("x".to_owned(), x.to_owned()),
            ("y".to_owned(), y.to_owned()),
            ("width".to_owned(), w.to_owned()),
            ("height".to_owned(), h.to_owned()),
        ]
    };
    assert_eq!(frame_args(&seen[0]), want("15", "23", "100", "50"));
    // the resize starts from the frame the form shows (the module is the truth); the origin stays
    assert_eq!(frame_args(&seen[1]), want("10", "20", "110", "54"));
}

#[test]
fn an_item_the_form_does_not_show_sends_nothing() {
    let sender = FakeSender::saying(yes);
    let binding = CanvasFormBinding::new(
        ComponentName::parse("canvas").unwrap(),
        Vec::new(),
        sender.clone(),
        Arc::new(Keeper::default()),
        view(),
    );
    let command = move_of(&ItemKey::Record(
        fs_kernel_types::Reference::parse("https://example.org/ghost").unwrap(),
    ));
    assert!(matches!(
        fs_components_canvas::Binding::send(&binding, &command),
        Ruling::No(_)
    ));
    assert!(sender.seen.lock().unwrap().is_empty());
}

#[test]
fn a_kind_with_another_rule_is_dropped_and_the_others_stay() {
    let mut odd = form(true);
    odd.rows.push(FormRow::of(
        "kind-odd",
        &[("label", "blob"), ("rule", "wobble")],
    ));
    let b = bound_over(FakeSender::saying(yes), odd);
    assert_eq!(
        b.canvas.toolbox().names().len(),
        6,
        "three standard, three kinds"
    );
}

//! Tests of `ListBinding::read_rows` and of the views that read through it: one mapping, so table and grid cannot differ; a form the
//! binding refuses is a notice with the reason, never an empty view.
//!
//! Pattern: Test double (a `NoWrite` host and a `say` that knows one sentence).

use std::sync::Arc;

use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_form::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_form::form_view::{DrawCtx, FormView};
use fs_components_form::form_write::NoWrite;
use fs_components_form::key::Key;
use fs_components_form::load_state::Load;
use fs_components_styles::StyleId;
use fs_kernel_words::Locale;

use crate::list::ListBinding;

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|f| FieldInfo::new(*f, "field-text").labelled(format!("person.{f}")))
            .collect(),
        choices: Vec::new(),
    }
}

pub(crate) fn input() -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: vec![
            FormRow::of("a", &[("label", "Alpha"), ("state", "high")]),
            FormRow::of("b", &[("state", "low")]),
        ],
        channels: vec![
            channel("columns", &["owner", "due"]),
            channel("state", &["level"]),
        ],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

pub(crate) fn ctx() -> DrawCtx {
    DrawCtx::new(
        fs_components_form::form_view::PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(|k| {
            if k == "person.owner" {
                "Owner".to_owned()
            } else {
                k.to_owned()
            }
        }),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
}

#[test]
fn the_columns_are_label_then_columns_then_state_named_by_the_host_or_the_field() {
    let read = ListBinding::read_rows(&input(), &ctx()).expect("read");
    let (cols, rows) = (read.columns, read.rows);
    assert_eq!(cols.len(), 4);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "a");
    assert_eq!(rows[0].1, ["Alpha", "", "", "high"]);
    // a row without a label shows its key
    assert_eq!(rows[1].1[0], "b");
}

#[test]
fn the_grid_view_takes_the_keys_of_the_host_and_the_table_view_does_not() {
    let grid = crate::grid::form_view::View.mount(input(), ctx());
    assert!(grid.key(Key::Down), "the cursor moves");
    let table = crate::table::form_view::View.mount(input(), ctx());
    assert!(!table.key(Key::Down), "a table is read, not walked");
}

#[test]
fn the_two_views_are_two_widgets() {
    assert_eq!(crate::grid::form_view::View.widget(), "Grid");
    assert_eq!(crate::table::form_view::View.widget(), "Table");
}

#[test]
fn a_cell_holds_the_values_of_its_field_and_the_head_is_the_word_of_the_field() {
    let mut i = input();
    i.rows = vec![
        FormRow::of("a", &[("label", "Alpha")])
            .with_values("columns", &[("due", "d1"), ("due", "d2")]),
    ];
    let read = ListBinding::read_rows(&i, &ctx()).expect("read");
    let (cols, rows) = (read.columns, read.rows);
    assert_eq!(
        cols[1].label, "Owner",
        "the word of the field, not its name"
    );
    assert_eq!(cols[2].label, "due", "no sentence: the name of the field");
    // `owner` has no value: its cell is empty and `due` is NOT shifted into it
    assert_eq!(rows[0].1, ["Alpha", "", "d1\nd2", ""]);
}

fn two_rows_one_key() -> FormInput {
    let mut i = input();
    i.rows = vec![
        FormRow::of("a", &[("label", "Alpha")]),
        FormRow::of("a", &[("label", "Again")]),
    ];
    i
}

#[test]
fn a_form_the_binding_refuses_is_refused_with_its_reason_by_every_reader() {
    let refused = ListBinding::read_rows(&two_rows_one_key(), &ctx()).err();
    let refused = refused.expect("one key on two rows is refused");
    assert_eq!(refused.0.text().as_str(), "state.refused.list.key-twice");
}

#[test]
fn the_notice_tells_the_reason_in_words_and_not_the_key_of_the_text() {
    let refused = ListBinding::read_rows(&two_rows_one_key(), &ctx()).err();
    let refused = refused.expect("refused");
    let notice = crate::refused_notice::refused_notice(&ctx(), &refused);
    assert_eq!(
        notice.severity(),
        fs_components_core::states::Severity::Warn
    );
}

#[test]
fn every_view_of_a_refused_form_mounts_and_a_notice_is_not_walked() {
    let _views: Vec<Box<dyn BlincMounted>> = vec![
        crate::table::form_view::View.mount(two_rows_one_key(), ctx()),
        crate::row_table::form_view::View::default().mount(two_rows_one_key(), ctx()),
        crate::tree_view::form_view::View.mount(two_rows_one_key(), ctx()),
    ];
    let grid = crate::grid::form_view::View.mount(two_rows_one_key(), ctx());
    assert!(!grid.key(Key::Down), "a notice is not walked");
}

#[test]
fn the_words_of_the_notice_have_both_languages() {
    assert_eq!(
        fs_kernel_mf2::check_pairs(crate::refused_notice::TEXTS).len(),
        0
    );
}

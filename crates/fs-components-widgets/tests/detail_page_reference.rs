//! `detail-page`: the actions of a reference field (card L-4). The page only draws what the write port of the window answers.
//!
//! Tests: the model (heads carry the target), the actions the port gives (enabled, locked with the reason, none without a target,
//! locked and never hidden for a window without a right) and the real mount (the attributes of the buttons, a click on a locked one).
//!
//! Mutants (each must turn a test red):
//! - a line is drawn enabled although `may_fire` refuses it          -> `a_refused_line_is_locked_with_its_reason_and_fires_nothing`
//! - a locked line is hidden instead of drawn locked                  -> `a_window_without_a_right_draws_the_action_locked_never_hidden`
//! - the target check is dropped (a plain field gets actions)         -> `a_field_without_a_target_draws_no_action`
//! - the line fires another record than the one the value refers to   -> `an_allowed_line_is_enabled_and_fires_its_entry_for_the_referenced_record`
//! - `heads` forgets the target                                       -> `heads_carry_the_target_of_a_reference_field`

#![allow(clippy::pedantic)]

mod common;

use std::sync::{Arc, Mutex};

use common::{Input, attr, layout_with, serial};
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow, TargetType};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{
    FormWrite, Gesture, NoWrite, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_core::menu::MenuLine;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::detail_page::form_view::{FIELDS, View, heads, sheet};
use fs_components_widgets::detail_page::{Field, ReferenceActions};
use fs_components_widgets::field_card::STYLES;
use fs_components_words::Locale;

type Log = Arc<Mutex<Vec<String>>>;

/// Offers `install` (allowed) and `remove` (refused: `no-right`) for every record.
struct Host(Log);

impl FormWrite for Host {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, g: Gesture<'_>, _r: Option<&str>) -> Result<(), WriteRefused> {
        match g.entry {
            Some("remove") => Err(WriteRefused::new("no-right")),
            Some(_) => Ok(()),
            None => Err(WriteRefused::ambiguous(trigger::MENU)),
        }
    }
    fn menu_lines(&self, _r: Option<&str>) -> Vec<MenuLine> {
        vec![
            MenuLine::plain("install".into()),
            MenuLine::plain("remove".into()),
        ]
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        _a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.may_fire(g, record)?;
        self.0.lock().unwrap().push(format!(
            "{} {}",
            g.entry.unwrap_or(""),
            record.unwrap_or("")
        ));
        Ok(WriteDone::default())
    }
}

fn say() -> Arc<dyn Fn(&str) -> String + Send + Sync> {
    Arc::new(|k: &str| match k {
        "menu.refused.no-right" => "You may not do this".to_owned(),
        other => other.to_owned(),
    })
}

fn input() -> FormInput {
    let map = vec![(
        FIELDS.to_owned(),
        ["package", "note"].map(str::to_owned).to_vec(),
    )];
    let row = FormRow::from_values(
        "offer",
        Vec::new(),
        &map,
        [("package", "pkg-7"), ("note", "hello"), ("label", "Offer")],
    )
    .with_values("label", &[("name", "Offer")]);
    FormInput {
        form: "single-record@1.2.0".to_owned(),
        rows: vec![row],
        channels: vec![ChannelInfo {
            name: FIELDS.to_owned(),
            fields: vec![
                FieldInfo::new("package", "field-reference")
                    .referring(TargetType::parse("Package")),
                FieldInfo::new("note", "field-text"),
            ],
            choices: Vec::new(),
        }],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(write: Arc<dyn FormWrite>) -> DrawCtx {
    DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        say(),
        Locale::english(),
        write,
        Arc::new(input),
    )
}

fn field(sheet_of: &FormInput, label: &str, c: &DrawCtx) -> Field {
    sheet(sheet_of, &sheet_of.rows[0], c).sections[0]
        .fields
        .iter()
        .find(|f| f.label == label)
        .cloned()
        .unwrap()
}

#[test]
fn heads_carry_the_target_of_a_reference_field() {
    let i = input();
    let h = heads(&i, FIELDS, &|k: &str| k.to_owned());
    assert_eq!(h[0].target, TargetType::parse("Package"));
    assert!(h[0].target.is_some());
    assert_eq!(h[1].target, None);
    let c = ctx(Arc::new(NoWrite));
    assert_eq!(
        field(&i, "package", &c).target,
        TargetType::parse("Package")
    );
    assert_eq!(field(&i, "package", &c).key_at(0), Some("pkg-7"));
    assert_eq!(field(&i, "note", &c).key_at(0), None);
}

#[test]
fn an_allowed_line_is_enabled_and_fires_its_entry_for_the_referenced_record() {
    let log = Log::default();
    let c = ctx(Arc::new(Host(Arc::clone(&log))));
    let f = field(&input(), "package", &c);
    let actions = ReferenceActions::in_window(&c).of(&f, 0);
    assert_eq!(actions.len(), 2, "one action per line of the host");
    assert_eq!(actions[0].spoken, "install");
    assert!(actions[0].locked.is_none());
    (actions[0].act)();
    assert_eq!(*log.lock().unwrap(), ["install pkg-7"]);
}

#[test]
fn a_refused_line_is_locked_with_its_reason_and_fires_nothing() {
    let log = Log::default();
    let c = ctx(Arc::new(Host(Arc::clone(&log))));
    let f = field(&input(), "package", &c);
    let actions = ReferenceActions::in_window(&c).of(&f, 0);
    let remove = &actions[1];
    assert_eq!(remove.spoken, "remove", "never hidden");
    assert_eq!(remove.locked, Some(WriteRefused::new("no-right")));
    assert_eq!(remove.why, "You may not do this");
    assert_eq!(remove.described(), "remove (You may not do this)");
    assert!(log.lock().unwrap().is_empty());
}

#[test]
fn a_field_without_a_target_draws_no_action() {
    let c = ctx(Arc::new(Host(Log::default())));
    let f = field(&input(), "note", &c);
    assert!(ReferenceActions::in_window(&c).of(&f, 0).is_empty());
}

#[test]
fn a_window_without_a_right_draws_the_action_locked_never_hidden() {
    let c = ctx(Arc::new(NoWrite));
    let f = field(&input(), "package", &c);
    let actions = ReferenceActions::in_window(&c).of(&f, 0);
    assert_eq!(actions.len(), 1, "the default port still draws one action");
    let a = &actions[0];
    assert!(a.locked.is_some());
    assert_eq!(a.locked.as_ref().unwrap().code, "gesture-unbound");
    assert_eq!(
        a.spoken, "detail-page.reference-actions",
        "the host's words"
    );
}

#[test]
fn the_real_mount_draws_buttons_enabled_and_locked_and_a_click_on_a_locked_one_does_nothing() {
    let _g = serial();
    let log = Log::default();
    let mounted = View.mount(input(), ctx(Arc::new(Host(Arc::clone(&log)))));
    let mut tree = layout_with(mounted.build(700.0, 500.0), 700.0, 500.0, STYLES);
    let id = |n: u32| format!("detail-page-field-0-0-action-{n}");
    assert_eq!(attr(&tree, &id(0), "aria-disabled"), None);
    assert_eq!(attr(&tree, &id(0), "title").as_deref(), Some("install"));
    assert_eq!(
        attr(&tree, &id(1), "aria-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(
        attr(&tree, &id(1), "aria-label").as_deref(),
        Some("remove (You may not do this)")
    );
    assert!(
        tree.query_by_id("detail-page-field-0-1-action-0").is_none(),
        "a plain field has none"
    );
    let mut pointer = Input::new();
    pointer.click(&mut tree, &id(1));
    assert!(
        log.lock().unwrap().is_empty(),
        "a locked action fires nothing"
    );
}

#[test]
fn keys_without_a_target_give_no_action_even_when_a_field_carries_them() {
    let c = ctx(Arc::new(Host(Log::default())));
    let f = Field::new("x", "v").referring(None, vec!["k".to_owned()]);
    assert_eq!(f.key_at(0), None);
    assert!(ReferenceActions::in_window(&c).of(&f, 0).is_empty());
}

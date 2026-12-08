//! The button "set" of an empty line of the frame at the side: it runs the host's command that asks for the field; where no command
//! does, it is drawn disabled ("not finished yet") and sends nothing.
//!
//! Mutants (each makes the named test fail):
//! M1 the button has no `on_click` -> `set_asks_the_hosts_question_and_sends_the_answer`;
//! M2 every empty line is disabled (`fill` of `FormDetail` is `None`, or the view mounts without `filled_by`) -> the same test;
//! M3 the disabled wrapper is left out -> `a_line_no_command_asks_for_is_disabled_and_sends_nothing`;
//! M4 the first menu line is taken whatever it asks -> the same test;
//! M5 a locked line, a locked field or a hidden field counts -> `a_lock_or_a_hidden_field_is_not_a_way_to_fill`;
//! M6 only the channel name is matched, not the module field -> `set_asks_the_hosts_question_and_sends_the_answer` (`notes`);
//! M7 the elements of a frame keep the grey text -> `an_empty_element_is_a_button_too`;
//! M8 two fields under one shown name take the first -> `one_name_for_two_fields_is_never_guessed`.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]

mod board_common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use board_common::Rig;
use fs_components_core::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::row_commands::FireRow;
use fs_components_core::states::Load;
use fs_components_fields::Say;
use fs_components_kanban::{
    BoardBench, Card, Column, DetailContent, DetailFrame, FieldSlot, Fill, FormDetail, FormSource,
    Labels, MemoryBoard, View,
};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

/// What stands in the way of the command `task.edit`.
#[derive(Clone, Copy, PartialEq)]
enum Lock {
    No,
    Line,
    Field,
    Hidden,
}

/// A module with `task.delete` (a confirmation, no fields) and `task.edit`, which asks for `due` and `notes` - nothing writes the
/// assignee.
struct Host {
    lock: Lock,
    fired: Mutex<Vec<String>>,
}

impl Host {
    fn new(lock: Lock) -> Arc<Self> {
        Arc::new(Self {
            lock,
            fired: Mutex::default(),
        })
    }
}

impl FormWrite for Host {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn menu_lines(&self, _: Option<&str>) -> Vec<MenuLine> {
        let edit = MenuLine::plain("task.edit".into());
        let edit = if self.lock == Lock::Line {
            edit.locked(WriteRefused::new("locked"))
        } else {
            edit
        };
        vec![MenuLine::plain("task.delete".into()), edit]
    }

    fn ask_of(&self, g: Gesture<'_>, _: Option<&str>) -> Result<Option<CommandAsk>, WriteRefused> {
        if g.entry != Some("task.edit") {
            return Ok(Some(CommandAsk::default()));
        }
        let items = ["due", "notes"]
            .map(|name| {
                let mut field = AskField::new(name, AskKind::default(), name);
                field.hidden = self.lock == Lock::Hidden;
                field.locked = (self.lock == Lock::Field).then(|| WriteRefused::new("locked"));
                AskItem::Field(field)
            })
            .to_vec();
        Ok(Some(CommandAsk {
            title: "Edit task".into(),
            items,
            confirm: None,
        }))
    }

    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.fired.lock().unwrap().push(format!(
            "{}:{}:{}:{}",
            g.entry.unwrap_or(g.trigger),
            record.unwrap_or_default(),
            g.answered,
            args.len()
        ));
        Ok(WriteDone::default())
    }
}

/// Keeps the questions the window was asked to show.
#[derive(Default)]
struct Asked(Mutex<Vec<AskRequest>>);

impl Overlays for Asked {
    fn open_menu(&self, _: MenuRequest) {}

    fn ask(&self, req: AskRequest) {
        self.0.lock().unwrap().push(req);
    }

    fn toast(&self, _: &str, _: bool) {}
}

fn channel(name: &str, fields: &[&str]) -> ChannelInfo {
    ChannelInfo {
        name: name.into(),
        fields: fields
            .iter()
            .map(|f| FieldInfo {
                name: (*f).into(),
                block: "field-text".into(),
                label: String::new(),
            })
            .collect(),
        choices: Vec::new(),
    }
}

/// One card without any value: the lines are due, assignee, description (set-0, set-1, set-2).
fn input() -> FormInput {
    FormInput {
        form: "cards-in-columns@1.4.0".into(),
        rows: vec![FormRow::of("b", &[("title", "Plain"), ("column", "todo")])],
        channels: vec![
            ChannelInfo {
                choices: vec![("todo".into(), "To do".into())],
                ..channel("column", &[])
            },
            channel("facts", &["due"]),
            channel("description", &["notes"]),
            channel("assignee", &["owner"]),
        ],
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

type Mount = Arc<dyn fs_components_core::form_view::BlincMounted>;

fn opened(host: Arc<Host>) -> (Rig, Mount, Arc<Asked>) {
    let asked = Arc::new(Asked::default());
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        fs_components_words::Locale::english(),
        host,
        Arc::new(input),
    )
    .with_overlays(asked.clone());
    let view: Mount = Arc::from(View.mount(input(), ctx));
    let mut rig = Rig::mounted(view.clone(), 1100.0, 640.0);
    rig.click("fs-board-card-b");
    (rig, view, asked)
}

fn state(rig: &Rig, id: &str) -> Option<String> {
    let node = rig
        .tree
        .query_by_id(id)
        .unwrap_or_else(|| panic!("no element {id}"));
    rig.tree
        .element_registry()
        .attribute(node, "data-state")
        .map(|v| v.to_string())
}

const DUE: &str = "fs-board-detail-set-0";
const ASSIGNEE: &str = "fs-board-detail-set-1";
const DESCRIPTION: &str = "fs-board-detail-set-2";

#[test]
fn set_asks_the_hosts_question_and_sends_the_answer() {
    let host = Host::new(Lock::No);
    let (mut rig, _view, asked) = opened(host.clone());
    for (n, id) in [DUE, DESCRIPTION].into_iter().enumerate() {
        assert_eq!(state(&rig, id), None, "{id} is live");
        rig.click(id);
        let req = asked.0.lock().unwrap()[n].clone();
        assert_eq!(
            (req.origin.as_str(), req.ask.title.as_str()),
            (id, "Edit task")
        );
    }
    assert!(host.fired.lock().unwrap().is_empty(), "asked first");
    let req = asked.0.lock().unwrap()[0].clone();
    (req.on_submit)(vec![WriteArg::text("due", "2026-12-24")]).unwrap();
    assert_eq!(*host.fired.lock().unwrap(), ["task.edit:b:true:1"]);
}

#[test]
fn a_line_no_command_asks_for_is_disabled_and_sends_nothing() {
    let host = Host::new(Lock::No);
    let (mut rig, _view, asked) = opened(host.clone());
    assert_eq!(state(&rig, ASSIGNEE).as_deref(), Some("unsupported"));
    rig.click(ASSIGNEE);
    assert!(asked.0.lock().unwrap().is_empty());
    assert!(host.fired.lock().unwrap().is_empty());
}

#[test]
fn a_lock_or_a_hidden_field_is_not_a_way_to_fill() {
    for lock in [Lock::Line, Lock::Field, Lock::Hidden] {
        let (rig, _view, _) = opened(Host::new(lock));
        for id in [DUE, ASSIGNEE, DESCRIPTION] {
            assert_eq!(state(&rig, id).as_deref(), Some("unsupported"), "{id}");
        }
    }
}

#[test]
fn one_name_for_two_fields_is_never_guessed() {
    // the host words every line the same: due (writable) and assignee (not) cannot be told apart
    let say: Arc<dyn Say> = Arc::new(|_: &str| "Same".to_owned());
    let host = Host::new(Lock::No);
    let source = Arc::new(FormSource::new(input(), host.clone(), say.clone()));
    let detail =
        FormDetail::new(source, say).filled_by(FireRow::new(host, Arc::new(str::to_owned)));
    assert!(detail.fill("b", "Same").is_none());
}

/// A program's own content with two empty elements: it fills only the first.
struct Elements(Arc<Mutex<Vec<String>>>);

impl DetailContent for Elements {
    fn frame(&self, _: &str) -> Option<DetailFrame> {
        let slot = || FieldSlot::unset("field-integer", "label.count");
        DetailFrame::new("t")
            .element("Count", slot())
            .and_then(|f| f.element("Other", slot()))
            .ok()
    }

    fn fill(&self, card: &str, name: &str) -> Option<Fill> {
        let (log, line) = (self.0.clone(), format!("{card}:{name}"));
        (name == "Count").then(|| -> Fill {
            Arc::new(move |origin: &str| log.lock().unwrap().push(format!("{line}@{origin}")))
        })
    }
}

#[test]
fn an_empty_element_is_a_button_too() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut column = Column::new("todo", "To do");
    column.cards = vec![Card::new("a", "A")];
    let bench = BoardBench::new(Arc::new(MemoryBoard::new(vec![column])), Labels::default())
        .id("B")
        .detail(Arc::new(Elements(log.clone())));
    let mut rig = Rig::new(bench, 1100.0, 640.0);
    rig.bench.open("a");
    rig.rebuild();
    assert_eq!(state(&rig, "B-detail-element-0-set"), None);
    assert_eq!(
        state(&rig, "B-detail-element-1-set").as_deref(),
        Some("unsupported")
    );
    rig.click("B-detail-element-1-set");
    rig.click("B-detail-element-0-set");
    assert_eq!(*log.lock().unwrap(), ["a:Count@B-detail-element-0-set"]);
}

#[test]
fn both_states_are_drawn_to_a_picture() {
    let (_rig, view, _) = opened(Host::new(Lock::No));
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-detail-set-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("board-detail-set-light.png");
    let canvas = Canvas::new(1100, 640, fs_components_kanban::styles());
    match draw_to_png(&canvas, move |w, h| view.build(w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => {
            other.unwrap();
            if std::env::var_os("FS_COMP_SHOTS").is_none() {
                std::fs::remove_file(&path).unwrap();
            }
        }
    }
}

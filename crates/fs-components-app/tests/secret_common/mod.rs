//! What the tests of the secret field share: a window with the command dialog drawn as a page, a fake vault, the scans of the canary.
//!
//! Tests: Test fixture.

#![allow(dead_code)]

#[path = "../menu_common/mod.rs"]
pub mod menu_common;

use blinc_core::events::event_types::KEY_DOWN;
use blinc_layout::div::div;
use blinc_layout::renderer::ElementType;
use fs_components_app::{AppWidget, AskEnv, AskWords, CommandDialog, Element, Screen, Surface};
use fs_components_fields::{Look, Say};
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::{WriteArg, WriteRefused, WriteValue};
use fs_components_form::secret::{SecretSink, TypedSecret};
use fs_components_styles::StyleId;
use fs_kernel_types::{ObjectId, SecretId};
use menu_common::Harness;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tracing::field::{Field, Visit};
use tracing::{Event, Metadata, span};

pub const CANARY: &str = "CANARY-7f3a-secret";
pub const PLANT: &str = "PLANT-0c1d-visible";
pub const SIZE: (f32, f32) = (700.0, 460.0);

/// The vault, as far as the dialog can tell: it keeps what it was given.
#[derive(Default)]
pub struct FakeVault {
    pub got: Mutex<Vec<String>>,
    pub discarded: AtomicUsize,
    pub refuse: Mutex<bool>,
}

impl SecretSink for FakeVault {
    fn submit(&self, typed: TypedSecret) -> Result<SecretId, WriteRefused> {
        if *self.refuse.lock().unwrap() {
            return Err(WriteRefused::new("vault-closed"));
        }
        let mut got = self.got.lock().unwrap();
        got.push(typed.expose_secret().clone());
        Ok(SecretId::new(ObjectId(
            [u8::try_from(got.len()).unwrap_or(u8::MAX); 16],
        )))
    }

    fn discard(&self, _id: SecretId) {
        self.discarded.fetch_add(1, Ordering::SeqCst);
    }
}

/// Every event of `tracing`, with its level.
#[derive(Default)]
pub struct Logs(Mutex<Vec<(tracing::Level, String)>>);

impl Logs {
    /// The text of the events up to `level` (`INFO`: errors, warnings and infos, what a release logs by default).
    pub fn up_to(&self, level: tracing::Level) -> String {
        let all = self.0.lock().unwrap();
        all.iter()
            .filter(|(l, _)| *l <= level)
            .map(|(_, t)| t.as_str())
            .collect()
    }
}

pub struct Said<'a>(&'a mut String);

impl Visit for Said<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

/// The subscriber that writes into the logs.
pub struct Catch(Arc<Logs>);

impl tracing::Subscriber for Catch {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut line = String::new();
        event.record(&mut Said(&mut line));
        self.0
            .0
            .lock()
            .unwrap()
            .push((*event.metadata().level(), line));
    }
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}

/// The dialog drawn as a page of the window (so its form state can be read), with the fake vault.
pub struct Page(CommandDialog, String);

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(div().w(width).h(height).child(self.0.build()))
    }
    fn styles(&self) -> String {
        format!(
            "{}{}{}{}",
            fs_components_widgets::styles(),
            fs_components_fields::field_styles(),
            fs_components_app::ASK_STYLES,
            self.1
        )
    }
}

pub struct Rig {
    pub h: Harness,
    pub dialog: CommandDialog,
    pub vault: Arc<FakeVault>,
    pub sent: Arc<Mutex<Vec<Vec<WriteArg>>>>,
    pub logs: Arc<Logs>,
}

pub fn ask() -> CommandAsk {
    let name = AskField::new("name", AskKind::Text, "Name");
    let mut token = AskField::secret("token", "Token");
    // a module that declares a value or a default for a secret: neither is shown nor kept
    token.values = vec![WriteValue::Text("DECLARED-VALUE".to_owned())];
    token.default = vec![WriteValue::Text("DECLARED-DEFAULT".to_owned())];
    CommandAsk {
        title: "Connect".to_owned(),
        items: vec![AskItem::Field(name), AskItem::Field(token)],
        confirm: None,
    }
}

pub fn say() -> Arc<dyn Say> {
    Arc::new(|key: &str| key.to_owned())
}

pub fn rig() -> Rig {
    rig_with(true)
}

/// The window with the dialog; `host_takes` false: the host refuses every submit.
pub fn rig_with(host_takes: bool) -> Rig {
    // one subscriber for the whole test binary: the first test sets it, the others share it
    static LOGS: std::sync::OnceLock<Arc<Logs>> = std::sync::OnceLock::new();
    let logs = LOGS
        .get_or_init(|| {
            let logs = Arc::new(Logs::default());
            let _ = tracing::subscriber::set_global_default(Catch(Arc::clone(&logs)));
            logs
        })
        .clone();
    let vault = Arc::new(FakeVault::default());
    let env = AskEnv::new(Look::new(StyleId::Admin, false))
        .say(say())
        .words(AskWords::default())
        .secrets(Arc::clone(&vault) as Arc<dyn SecretSink>);
    let sent: Arc<Mutex<Vec<Vec<WriteArg>>>> = Arc::default();
    let keep = Arc::clone(&sent);
    let dialog = CommandDialog::from_ask(&ask(), env).on_submit(move |args| {
        keep.lock().unwrap().push(args);
        if host_takes {
            Ok(())
        } else {
            Err(fs_components_form::ask::AskRefused {
                field: None,
                reason: "host-refused".to_owned(),
            })
        }
    });
    let sheet = fs_components_styles::styles::block_tokens::sheet(fs_components_themes::style(
        StyleId::Admin,
    ));
    let app = AppWidget::new(
        "Secret",
        vec![Screen::new("a", "A", Arc::new(Page(dialog.clone(), sheet)))],
    )
    .unwrap();
    let h = Harness::new(app, SIZE.0, SIZE.1);
    Rig {
        h,
        dialog,
        vault,
        sent,
        logs,
    }
}

impl Rig {
    pub fn type_into(&mut self, id: &str, text: &str) {
        self.h.click(id);
        for ch in text.chars() {
            self.h
                .tree
                .broadcast_text_input_event(ch, false, false, false, false);
            self.h.frame();
        }
    }

    pub fn key(&mut self, code: u32, ctrl: bool) {
        self.h
            .tree
            .broadcast_key_event(KEY_DOWN, code, false, ctrl, false, false);
        self.h.frame();
    }

    /// Every text the window draws and every attribute an assistive technology reads (the tree dump of a picture run).
    pub fn tree_dump(&self) -> String {
        let mut all = String::new();
        let registry = self.h.tree.element_registry();
        for (id, node) in self.h.tree.iter_nodes() {
            match &node.element_type {
                ElementType::Text(t) => all.push_str(&t.content),
                ElementType::StyledText(t) => all.push_str(&t.content),
                _ => {}
            }
            for class in registry.get_classes(id).unwrap_or_default() {
                all.push_str(&class);
            }
            all.push('\n');
        }
        all
    }

    /// What the dialog keeps as form state: its arguments now and the sentences at its fields.
    pub fn state_dump(&self) -> String {
        let groups = self.dialog.groups();
        format!(
            "{:?} {:?} {:?} {:?}",
            groups.values(),
            groups.said_at("token"),
            groups.said_at("name"),
            groups.said_general()
        )
    }
}

pub fn bullets(n: usize) -> String {
    "\u{2022}".repeat(n)
}

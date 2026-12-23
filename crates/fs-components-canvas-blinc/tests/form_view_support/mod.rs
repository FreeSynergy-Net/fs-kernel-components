//! What the form view tests stand on: a fake host write port that records every gesture, a fake form and a mounted view.
//!
//! Pattern: Test Double + Object Mother.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use fs_components_canvas::{Canvas, ToolName};
use fs_components_canvas_blinc::form_view::{Assembled, View};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::DrawCtx;
use fs_components_core::form_view::PlaceInfo;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_form::load_state::Load;
use fs_components_styles::StyleId;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_words::Locale;

/// What the host was asked: the gesture, the record and the arguments as `name=text`.
pub type Call = (String, Option<String>, Vec<(String, String)>);

/// How the fake host answers.
#[derive(Clone, Copy)]
pub enum Host {
    /// Everything is allowed and done.
    Allows,
    /// The gesture may be used, the module refuses the call with this code.
    Refuses(&'static str),
    /// The gesture is locked (no right) with this code.
    Locks(&'static str),
    /// Only this gesture may fire; every other is locked (`unbound`).
    Only(&'static str),
}

/// The fake host: records the calls, answers as told, and keeps the form the next `reread` gives.
pub struct FakeHost {
    pub calls: Mutex<Vec<Call>>,
    pub answer: Host,
    pub next_form: Mutex<FormInput>,
}

impl FakeHost {
    pub fn new(answer: Host) -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
            answer,
            next_form: Mutex::new(form(true)),
        })
    }

    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

impl FormWrite for FakeHost {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }

    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        match self.answer {
            Host::Locks(code) => Err(WriteRefused::new(code)),
            Host::Only(slot) if slot != gesture.trigger => {
                Err(WriteRefused::unbound(gesture.trigger))
            }
            _ => Ok(()),
        }
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let named = args
            .iter()
            .map(|a| match &a.value {
                fs_components_core::form_write::WriteValue::Text(t) => (a.name.clone(), t.clone()),
                other => (a.name.clone(), format!("{other:?}")),
            })
            .collect();
        self.calls.lock().unwrap().push((
            gesture.trigger.to_owned(),
            record.map(str::to_owned),
            named,
        ));
        match self.answer {
            Host::Refuses(code) => Err(WriteRefused::new(code)),
            _ => Ok(WriteDone::default()),
        }
    }
}

/// The form: two items, one link, the three frame kinds `rect`, `ellipse`, `line` (as rows of the channel `frame-kinds`).
pub fn form(with_kinds: bool) -> FormInput {
    let mut rows = vec![
        FormRow::of(
            "https://example.org/a",
            &[("x", "10"), ("y", "20"), ("width", "100"), ("height", "50")],
        )
        .with_values("links", &[("links", "https://example.org/b")]),
        FormRow::of(
            "https://example.org/b",
            &[
                ("x", "300"),
                ("y", "0"),
                ("width", "100"),
                ("height", "50"),
                ("label", "B"),
            ],
        ),
    ];
    if with_kinds {
        for (word, rule) in [("rect", "box"), ("ellipse", "box"), ("line", "segment")] {
            rows.push(FormRow::of(
                &format!("kind-{word}"),
                &[("label", word), ("rule", rule)],
            ));
        }
    }
    FormInput {
        form: "drawing@1.0.0".to_owned(),
        rows,
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// The context of the window over `host`; `reread` gives what `host.next_form` holds.
pub fn ctx(host: &Arc<FakeHost>) -> DrawCtx {
    let again = Arc::clone(host);
    DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::clone(host) as Arc<dyn FormWrite>,
        Arc::new(move || again.next_form.lock().unwrap().clone()),
    )
}

/// The view mounted over `input` and drawn once (800 x 600), with its canvas.
pub fn mounted(host: &Arc<FakeHost>, input: FormInput) -> (Assembled, Arc<Canvas>) {
    window();
    let assembled = View.assemble(input, ctx(host));
    let _div = assembled.mounted.build(800.0, 600.0);
    let canvas = assembled.painter.widget().expect("drawn").canvas().clone();
    (assembled, canvas)
}

pub fn use_tool(canvas: &Canvas, name: &str) {
    let _told = canvas.toolbox().activate(&ToolName::parse(name).unwrap());
}

/// What Blinc needs before an element is built: the context state and a theme, once per process.
pub fn window() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        fs_components_render::ensure_context_state();
        blinc_theme::ThemeState::init(
            fs_components_render::host_theme_bundle(),
            blinc_theme::ColorScheme::Light,
        );
    });
}

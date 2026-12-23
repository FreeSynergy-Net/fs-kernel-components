//! What the form binding tests stand on: a fake sender, a painter that keeps the canvas, a fake form and a mounted canvas.
//!
//! Pattern: Test Double + Object Mother.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use crate::support::view;
use blinc_layout::div::{Div, div};
use fs_components_canvas::{
    Canvas, CanvasFormBinding, CanvasPainter, SharedReading, SlotReport, SlotSender,
};
use fs_components_core::flat::{FlatCtx, FormBinding, MountedForm, ValueOnFlat};
use fs_components_form::capability::Told;
use fs_components_form::component::{
    ChooseComponent, ComponentChoice, ComponentName, ComponentRole, ItemKey, Room,
};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_view::DrawCtx;
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_components_styles::StyleId;
use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::value_kind::ValueKindName;
use fs_kernel_words::Locale;

/// The fake form side: it records the reports and answers the same each time.
pub struct FakeSender {
    pub seen: Mutex<Vec<SlotReport>>,
    pub answer: fn() -> Told,
}

impl FakeSender {
    pub fn saying(answer: fn() -> Told) -> Arc<Self> {
        Arc::new(Self {
            seen: Mutex::new(Vec::new()),
            answer,
        })
    }
}

impl SlotSender for FakeSender {
    fn send(&self, report: &SlotReport) -> Told {
        self.seen.lock().unwrap().push(report.clone());
        (self.answer)()
    }
}

/// A painter that draws nothing and keeps the canvas it was given, for the test to drive.
#[derive(Default)]
pub struct Keeper(Mutex<Option<Arc<Canvas>>>);

impl CanvasPainter for Keeper {
    fn paint(
        &self,
        canvas: &Arc<Canvas>,
        _shown: &SharedReading,
        _draw: &DrawCtx,
        _room: Room,
    ) -> Div {
        *self.0.lock().unwrap() = Some(Arc::clone(canvas));
        div()
    }
}

pub struct NoPrimitives;

impl ChooseComponent<dyn ValueOnFlat> for NoPrimitives {
    fn choose(&self, _k: &ValueKindName, _r: &ComponentRole) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

pub fn ctx() -> FlatCtx {
    FlatCtx {
        draw: DrawCtx::new(
            PlaceInfo::default(),
            (fs_components_themes::style(StyleId::Admin), false),
            Arc::new(str::to_owned),
            Locale::english(),
            Arc::new(NoWrite),
            Arc::new(|| form(true)),
        ),
        components: Arc::new(NoPrimitives),
    }
}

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
        for (word, rule, icon) in [
            ("rect", "box", "draw-rectangle"),
            ("ellipse", "box", "draw-ellipse"),
            ("line", "segment", "draw-line"),
        ] {
            let mut pairs = vec![("label", word), ("rule", rule)];
            if word != "ellipse" && word != "line" {
                pairs.push(("icon", icon));
            }
            rows.push(FormRow::of(&format!("kind-{word}"), &pairs));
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

pub struct Bound {
    pub canvas: Arc<Canvas>,
    pub mounted: Box<dyn MountedForm>,
    pub keys: Vec<ItemKey>,
}

/// A canvas mounted over the fake form (the binding is the one under test).
pub fn bound(sender: Arc<dyn SlotSender>, with_kinds: bool) -> Bound {
    bound_over(sender, form(with_kinds))
}

pub fn bound_over(sender: Arc<dyn SlotSender>, input: FormInput) -> Bound {
    let keeper = Arc::new(Keeper::default());
    let binding = CanvasFormBinding::new(
        ComponentName::parse("canvas").unwrap(),
        Vec::new(),
        sender,
        Arc::clone(&keeper) as Arc<dyn CanvasPainter>,
        view(),
    );
    let mounted = binding.mount(input, ctx()).expect("the form fits");
    let _ = mounted.build(Room {
        width: 800.0,
        height: 600.0,
    });
    let canvas = keeper.0.lock().unwrap().clone().expect("painted");
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = HasState::tell(canvas.as_ref(), aspect, Ruling::Yes(Allowed));
    }
    let keys = canvas
        .items()
        .all()
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    Bound {
        canvas,
        mounted,
        keys,
    }
}

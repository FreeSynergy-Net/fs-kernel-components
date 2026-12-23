//! `breadcrumb` as a view of the form `rows`, over fixed rows (no module): the steps in the order of the host, the press on a step is
//! the gesture `activate` for the key of the row, a refusal does nothing and says why. A picture of the three steps is kept when
//! `FS_COMP_SHOTS` names a directory.
//!
//! Pattern: Test double (a recording write port for gestures; recording overlays for the toast).
//!
//! Mutants (each must turn a test red):
//! - a press fires nothing, twice, or for another row   -> `a_press_on_the_middle_step_fires_activate_once_with_its_key`
//! - a refused step fires anyway or says nothing        -> `a_step_the_host_refuses_fires_nothing_and_says_why`
//! - the steps are not the rows in order                -> `the_steps_are_the_rows_in_the_order_of_the_host`

mod common;
#[path = "common/styled.rs"]
mod styled;

use std::sync::{Arc, Mutex};

use common::{Input, serial};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_view::PlaceInfo;
use fs_components_form::form_view::{DrawCtx, FormView};
use fs_components_form::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_form::load_state::Load;
use fs_components_form::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_styles::StyleId;
use fs_components_widgets::breadcrumb::form_view::{View, crumbs};
use fs_kernel_words::Locale;

/// Records the gestures that went through; the key in `refuse` is refused with a code.
struct Host {
    refuse: Option<&'static str>,
    fired: Mutex<Vec<(String, Option<String>)>>,
}

impl FormWrite for Host {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn may_fire(&self, gesture: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        if record == self.refuse {
            return Err(WriteRefused::new("no-right"));
        }
        let _ = gesture;
        Ok(())
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.fired
            .lock()
            .unwrap()
            .push((gesture.trigger.to_owned(), record.map(str::to_owned)));
        Ok(WriteDone::default())
    }
}

/// Keeps what was said as a toast.
#[derive(Default)]
struct Toasts(Mutex<Vec<String>>);

impl Overlays for Toasts {
    fn open_menu(&self, _req: MenuRequest) {}

    fn ask(&self, _req: AskRequest) {}

    fn toast(&self, text: &str, _undo: bool) {
        self.0.lock().unwrap().push(text.to_owned());
    }
}

fn input() -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: vec![
            FormRow::of("home", &[("label", "My files")]),
            FormRow::of("docs", &[("label", "Documents")]),
            FormRow::of("report", &[("label", "Report"), ("state", "current")]),
        ],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn mount(refuse: Option<&'static str>) -> (Box<dyn BlincMounted>, Arc<Host>, Arc<Toasts>) {
    let host = Arc::new(Host {
        refuse,
        fired: Mutex::new(Vec::new()),
    });
    let toasts = Arc::new(Toasts::default());
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (fs_components_themes::style(StyleId::Admin), false),
        Arc::new(str::to_owned),
        Locale::english(),
        host.clone(),
        Arc::new(input),
    )
    .with_overlays(toasts.clone());
    (View.mount(input(), ctx), host, toasts)
}

#[test]
fn the_view_is_the_widget_breadcrumb() {
    assert_eq!(View.widget(), "Breadcrumb");
}

#[test]
fn the_steps_are_the_rows_in_the_order_of_the_host() {
    let steps = crumbs(&input(), &str::to_owned);
    let seen: Vec<(&str, &str)> = steps
        .iter()
        .map(|c| (c.key.as_str(), c.label.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("home", "My files"),
            ("docs", "Documents"),
            ("report", "Report")
        ]
    );
}

#[test]
fn a_press_on_the_middle_step_fires_activate_once_with_its_key() {
    let _g = serial();
    let (way, host, _) = mount(None);
    let mut tree = common::layout(way.build(600.0, 60.0), 600.0, 60.0);
    Input::new().click(&mut tree, "breadcrumb-crumb-1");
    assert_eq!(
        *host.fired.lock().unwrap(),
        [(trigger::ACTIVATE.to_owned(), Some("docs".to_owned()))]
    );
}

#[test]
fn a_step_the_host_refuses_fires_nothing_and_says_why() {
    let _g = serial();
    let (way, host, toasts) = mount(Some("docs"));
    let mut tree = common::layout(way.build(600.0, 60.0), 600.0, 60.0);
    Input::new().click(&mut tree, "breadcrumb-crumb-1");
    assert!(host.fired.lock().unwrap().is_empty());
    assert_eq!(toasts.0.lock().unwrap().len(), 1, "the reason is said once");
}

#[test]
fn a_refresh_with_a_longer_way_draws_the_new_steps() {
    let _g = serial();
    let (way, host, _) = mount(None);
    let mut next = input();
    next.rows
        .push(FormRow::of("q4", &[("label", "Quarter four")]));
    way.refresh(next);
    let mut tree = common::layout(way.build(600.0, 60.0), 600.0, 60.0);
    Input::new().click(&mut tree, "breadcrumb-crumb-2");
    assert_eq!(host.fired.lock().unwrap()[0].1.as_deref(), Some("report"));
}

#[test]
fn the_way_is_drawn_in_a_style_light_and_dark() {
    let _g = serial();
    let css = fs_components_widgets::styles();
    let (way, _, _) = mount(None);
    let way: Arc<dyn BlincMounted> = Arc::from(way);
    for dark in [false, true] {
        let w = Arc::clone(&way);
        let img = styled::draw_styled(
            move || w.build(520.0, 60.0),
            600,
            60,
            StyleId::Admin,
            dark,
            &css,
            "breadcrumb-form-view.png",
        );
        let ground = styled::ground_of(&img);
        let ink = img
            .pixels()
            .filter(|p| {
                (0..3)
                    .map(|i| i32::from(p.0[i].abs_diff(ground[i])))
                    .sum::<i32>()
                    > 40
            })
            .count();
        assert!(ink > 100, "nearly empty ({ink} ink pixels), dark={dark}");
    }
}

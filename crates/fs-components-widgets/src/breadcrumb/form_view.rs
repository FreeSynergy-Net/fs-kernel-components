//! The breadcrumb as a [`FormView`] of the form `rows`: one step per row, in the order of the host, the channel `label` is the step
//! (the last row is the place itself); pressing a step is the gesture `activate` for the key of that row (the slot `activate` of the
//! block), through the host's write port.
//!
//! The words of the navigation come from [`Labels`] in the language of the reader. A step the host does not let be opened, or a
//! refusal of the host, does nothing and says why as a toast, like a row of a list.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, [`Crumb`]s out, a press out as a gesture through the port).

use crate::refusal::sentence;
use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_view::prelude::{BlincFormView, BlincMounted};
use fs_components_core::row_commands::{FireRow, RowEvents};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, Mounted};
use fs_components_form::unit_view;
use fs_kernel_words::Localized;

use super::{Breadcrumb, Crumb, Labels};
use fs_components_form::form_write::trigger::ACTIVATE;

/// The widget this view is (`widget` of the block `breadcrumb`).
pub const WIDGET: &str = "Breadcrumb";

/// The id of the row of steps; its steps are `breadcrumb-crumb-<index>`.
const ID: &str = "breadcrumb";

unit_view! {
    /// The view of the block `breadcrumb`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let crumbs = crumbs(&input, &*ctx.say);
        Box::new(MountedCrumbs(Mutex::new((ctx, crumbs))))
    }
}

/// The steps of `input`: one per row, the label of the row as the words of the step.
#[must_use]
pub fn crumbs(input: &FormInput, say: &dyn Fn(&str) -> String) -> Vec<Crumb> {
    input
        .rows
        .iter()
        .map(|r| Crumb::new(r.key.as_str(), r.label_in("label", say)))
        .collect()
}

/// The way as an element: a press asks the host to `activate` the step; no right or a refusal shows the reason and does nothing else.
fn make(ctx: &DrawCtx, crumbs: Vec<Crumb>) -> Breadcrumb {
    let overlays = Arc::clone(&ctx.overlays);
    let fire = FireRow::in_window(ctx).said_to(Arc::new(move |_, reason| {
        overlays.toast(&sentence(reason), false);
    }));
    Breadcrumb::new(crumbs, ID)
        .labels(&Labels::for_locale(&ctx.locale))
        .on_choose(Arc::new(move |key| match fire.allowed(ACTIVATE, key) {
            Ok(()) => {
                // a refusal of the module is told by the flow; the next answer of the host says where the person is
                let _ = fire.activate_from(key, ID);
            }
            Err(reason) => fire.refused(key, &reason),
        }))
}

/// The context and the steps last seen.
struct MountedCrumbs(Mutex<(DrawCtx, Vec<Crumb>)>);

impl BlincMounted for MountedCrumbs {
    fn build(&self, width: f32, _height: f32) -> Div {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let way = make(&held.0, held.1.clone());
        div().w(width).child_box(Box::new(way.build(width)))
    }
}

impl Mounted for MountedCrumbs {
    fn refresh(&self, input: FormInput) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.1 = crumbs(&input, &*held.0.say);
    }
}

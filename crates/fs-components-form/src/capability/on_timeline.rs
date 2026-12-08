//! Items in time.
//!
//! Pattern: Mixin over a State object – the shown range, zoom and today live in [`TimeWindow`].

use std::sync::{Arc, Mutex};

use fs_types::TimeSpan;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::Told;
use crate::clock::Clock;
use crate::component::{ItemKey, Mounted, ViewState, word_name};

word_name!(
    /// A zoom step by name (`day`, `week`, `month`): the steps are data.
    Zoom
);

/// What [`TimeWindow`] keeps.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
struct Shown {
    span: TimeSpan,
    zoom: Option<Zoom>,
}

/// Pattern: State – the window onto time, written once for every component; "today" comes from the clock, the zoom steps
/// are data.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct TimeWindow {
    clock: Arc<dyn Clock>,
    steps: Vec<Zoom>,
    shown: Mutex<Shown>,
}

impl TimeWindow {
    /// A window with these zoom steps.
    pub fn new(clock: Arc<dyn Clock>, steps: Vec<Zoom>) -> Self {
        Self {
            clock,
            steps,
            shown: Mutex::new(Shown {
                span: TimeSpan::default(),
                zoom: None,
            }),
        }
    }

    /// What is shown.
    pub fn shown(&self) -> TimeSpan {
        todo!("CV-3d body")
    }

    /// Where `item` lies.
    pub fn span_of(&self, item: &ItemKey) -> Option<TimeSpan> {
        todo!("CV-3d body: {item:?}")
    }

    /// Show `span`.
    pub fn go(&self, span: &TimeSpan) -> Told {
        todo!("CV-3d body: {span:?}")
    }

    /// Show today.
    pub fn today(&self) -> Told {
        todo!("CV-3d body")
    }

    /// Change the step.
    pub fn zoom(&self, to: &Zoom) -> Told {
        todo!("CV-3d body: {to:?}")
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3d body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3d body: {view:?}")
    }
}

/// Pattern: Mixin over a State object – a timeline.
pub trait OnTimeline: Mounted {
    /// The ONE accessor a component writes.
    fn window(&self) -> &TimeWindow;

    /// Show `span`.
    fn go(&self, span: &TimeSpan) -> Told {
        self.window().go(span)
    }

    /// Show today.
    fn today(&self) -> Told {
        self.window().today()
    }

    /// Zoom to `to`.
    fn zoom(&self, to: &Zoom) -> Told {
        self.window().zoom(to)
    }
}

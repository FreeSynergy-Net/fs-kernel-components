//! A pannable, zoomable 2D view.
//!
//! Pattern: Mixin over a State object – the view lives in [`Viewing`] (a [`View2d`] kept behind a lock); the logic of pan, zoom
//! and fit is `View2d`'s, written once. A holder (a picture view, a canvas, a map) only hands out the state.

use std::sync::Mutex;

use fs_kernel_decision::{NeedKey, Needed, Pending};

use super::{Told, done, lock};
use crate::component::{Mounted, ViewState};
use crate::state::Reason;
use crate::view2d::{Coord, Extent, Offset, Pixel, Point, Scale, Shown, Steps, View2d};

/// What [`Viewing`] keeps.
struct Looking {
    view: View2d,
    /// `false` for [`Viewing::none`] (Null Object): every order is refused.
    live: bool,
}

/// Pattern: State (with a Null Object) – the current [`View2d`], written once for every component. An order is answered with
/// `Told`: `Yes` changed or unchanged; a fit that the limits stop short is `NotYet` (`viewport.room`, the view is the nearest
/// allowed); a fit with no point is `NotYet` (`viewport.points`); a holder without a view says `No`.
pub struct Viewing {
    looking: Mutex<Looking>,
}

impl Viewing {
    /// A live view starting at `view`.
    #[must_use]
    pub fn new(view: View2d) -> Self {
        Self {
            looking: Mutex::new(Looking { view, live: true }),
        }
    }

    /// No view (Null Object): reads `view` and refuses every order.
    #[must_use]
    pub fn none(view: View2d) -> Self {
        Self {
            looking: Mutex::new(Looking { view, live: false }),
        }
    }

    /// The view as it is now.
    pub fn view(&self) -> View2d {
        lock(&self.looking).view
    }

    /// Take `next` as the view; `Yes` says whether it changed.
    fn put(&self, step: impl FnOnce(&View2d) -> View2d) -> Told {
        let mut looking = lock(&self.looking);
        if !looking.live {
            return no_view();
        }
        let next = step(&looking.view);
        let changed = next != looking.view;
        looking.view = next;
        done(changed)
    }

    /// The screen size of the view changed (the window was resized); centre and scale stay.
    pub fn resize(&self, extent: Extent) -> Told {
        self.put(|view| view.resized(extent))
    }

    /// Move the centre.
    pub fn pan(&self, by: Offset) -> Told {
        self.put(|view| view.panned(by))
    }

    /// Zoom around the centre.
    pub fn zoom_by(&self, steps: Steps) -> Told {
        self.put(|view| view.zoomed(steps))
    }

    /// Zoom around the world place under `anchor`.
    pub fn zoom_at(&self, steps: Steps, anchor: Pixel) -> Told {
        self.put(|view| view.zoomed_at(steps, anchor))
    }

    /// Show all `points` whole. When the limits stop it short the view is the nearest allowed and the answer is `NotYet`.
    pub fn fit(&self, points: &[Point]) -> Told {
        let mut looking = lock(&self.looking);
        if !looking.live {
            return no_view();
        }
        let Some((next, shown)) = looking.view.fitted(points) else {
            return Told::NotYet(Pending::missing(Needed::of(NeedKey::fixed(
                "viewport.points",
            ))));
        };
        let changed = next != looking.view;
        looking.view = next;
        match shown {
            Shown::Whole => done(changed),
            Shown::Partial => Told::NotYet(Pending::missing(Needed::of(NeedKey::fixed(
                "viewport.room",
            )))),
        }
    }

    /// The view state, to be handed to another component (centre and scale).
    pub fn keep(&self) -> ViewState {
        let view = self.view();
        let mut kept = ViewState::EMPTY;
        kept.push("centre-x", &view.centre().x().get().to_string());
        kept.push("centre-y", &view.centre().y().get().to_string());
        kept.push("scale", &view.scale().get().to_string());
        kept
    }

    /// Take over the view state another component kept; what does not read as a number changes nothing.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let (mut x, mut y, mut scale) = (None, None, None);
        for (key, text) in view.entries() {
            let number = text.parse::<f64>().ok();
            match key.as_str() {
                "centre-x" => x = number.and_then(|n| Coord::new(n).ok()),
                "centre-y" => y = number.and_then(|n| Coord::new(n).ok()),
                "scale" => scale = number.and_then(|n| Scale::new(n).ok()),
                _ => {}
            }
        }
        let (Some(x), Some(y), Some(scale)) = (x, y, scale) else {
            return done(false);
        };
        self.put(|now| now.looking_at(Point::of(x, y), scale))
    }
}

fn no_view() -> Told {
    Told::No(Reason::refused(409, "no-view"))
}

/// Pattern: Mixin over a State object – a component with a pannable, zoomable view (`PictureView`, `Canvas`, later `Map`).
pub trait Viewport: Mounted {
    /// The ONE accessor a component writes.
    fn viewport(&self) -> &Viewing;

    /// The view as it is now.
    fn view(&self) -> View2d {
        self.viewport().view()
    }

    /// Move the centre by `by`.
    fn pan(&self, by: Offset) -> Told {
        self.viewport().pan(by)
    }

    /// Zoom around the centre.
    fn zoom_by(&self, steps: Steps) -> Told {
        self.viewport().zoom_by(steps)
    }

    /// Zoom around the place under `anchor`.
    fn zoom_at(&self, steps: Steps, anchor: Pixel) -> Told {
        self.viewport().zoom_at(steps, anchor)
    }

    /// Show all `points` whole (`NotYet` when the limits stop it short).
    fn fit(&self, points: &[Point]) -> Told {
        self.viewport().fit(points)
    }
}

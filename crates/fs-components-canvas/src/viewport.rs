//! The capability: a component whose view can be panned, zoomed and fitted.
//!
//! Pattern: Mixin over a State object – the logic is [`View2d`]; a holder only keeps the current value and answers
//! [`Viewport::tell`]. Tell, don't ask: the caller says what it wants and gets the new view or the reason for a refusal.

use std::sync::{Mutex, PoisonError};

use crate::{Offset, Pixel, Point, Refusal, Steps, View2d};

/// What a caller wants of a view (a closed set, decided in ONE place: [`View2d::apply`]).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum ViewOrder {
    /// Move the centre.
    Pan(Offset),
    /// Zoom around the centre.
    Zoom(Steps),
    /// Zoom, keeping the world place under the pixel.
    ZoomAt(Steps, Pixel),
    /// Show all these places whole.
    Fit(Vec<Point>),
}

/// The new view, or why not.
pub type Viewed = Result<View2d, Refusal>;

impl View2d {
    /// The view after `order`.
    ///
    /// # Errors
    /// `NothingToFit` for a fit with no point.
    pub fn apply(&self, order: &ViewOrder) -> Viewed {
        match order {
            ViewOrder::Pan(by) => Ok(self.panned(*by)),
            ViewOrder::Zoom(steps) => Ok(self.zoomed(*steps)),
            ViewOrder::ZoomAt(steps, anchor) => Ok(self.zoomed_at(*steps, *anchor)),
            ViewOrder::Fit(points) => self.fitted(points),
        }
    }
}

/// Pattern: Mixin over a State object – a component with a pannable, zoomable view (`PictureView`, `Canvas`, later `Map`).
pub trait Viewport: Send + Sync {
    /// The view as it is now.
    fn view(&self) -> View2d;

    /// The ONE method a holder writes: carry out `order`, keep the result, answer with it.
    ///
    /// # Errors
    /// The refusal of the order, or `NoView` of a holder without a view.
    fn tell(&self, order: ViewOrder) -> Viewed;

    /// Move the centre by `by`.
    ///
    /// # Errors
    /// As [`Viewport::tell`].
    fn pan(&self, by: Offset) -> Viewed {
        self.tell(ViewOrder::Pan(by))
    }

    /// Zoom around the centre.
    ///
    /// # Errors
    /// As [`Viewport::tell`].
    fn zoom(&self, steps: Steps) -> Viewed {
        self.tell(ViewOrder::Zoom(steps))
    }

    /// Zoom around the world place under `anchor`.
    ///
    /// # Errors
    /// As [`Viewport::tell`].
    fn zoom_at(&self, steps: Steps, anchor: Pixel) -> Viewed {
        self.tell(ViewOrder::ZoomAt(steps, anchor))
    }

    /// Show all `points` whole.
    ///
    /// # Errors
    /// `NothingToFit` for no point.
    fn fit(&self, points: &[Point]) -> Viewed {
        self.tell(ViewOrder::Fit(points.to_vec()))
    }
}

/// Pattern: State holder – keeps the current [`View2d`]; the ordinary holder every component can embed.
#[derive(Debug)]
pub struct ViewHolder {
    view: Mutex<View2d>,
}

impl ViewHolder {
    /// A holder starting at `view`.
    #[must_use]
    pub fn new(view: View2d) -> Self {
        Self {
            view: Mutex::new(view),
        }
    }
}

impl Viewport for ViewHolder {
    fn view(&self) -> View2d {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, order: ViewOrder) -> Viewed {
        let mut held = self.view.lock().unwrap_or_else(PoisonError::into_inner);
        let next = held.apply(&order)?;
        *held = next;
        Ok(next)
    }
}

/// Pattern: Null Object – a holder with no view: it keeps the one it was made with and refuses every order.
#[derive(Debug)]
pub struct NoViewport(View2d);

impl NoViewport {
    /// Refuses everything; `view` is only what it answers when read.
    #[must_use]
    pub fn new(view: View2d) -> Self {
        Self(view)
    }
}

impl Viewport for NoViewport {
    fn view(&self) -> View2d {
        self.0
    }

    fn tell(&self, _order: ViewOrder) -> Viewed {
        Err(Refusal::NoView)
    }
}

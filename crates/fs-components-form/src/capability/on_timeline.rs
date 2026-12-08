//! Items in time.
//!
//! Pattern: Mixin over a State object – the shown range, zoom and today live in [`TimeWindow`].

use fs_types::TypeProblem;
use fs_types::Utc;
use fs_types::contract_name::CheckedName;

use super::Told;
use crate::component::{ItemKey, Mounted, word_name};

word_name!(
    /// A zoom step by name (`day`, `week`, `month`): the steps are data.
    Zoom
);

/// Pattern: Value Object – whether a span has times of day. A closed set (RFC 8984 `showWithoutTime`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// With times.
    Timed,
    /// Whole days.
    AllDay,
}

/// Pattern: Value Object – a stretch of time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// Start.
    pub first: Utc,
    /// End.
    pub last: Utc,
    /// Timed or whole days.
    pub kind: SpanKind,
}

/// Pattern: State – the window onto time; "today" comes from the clock of the context.
pub trait TimeWindow: Send + Sync {
    /// What is shown.
    fn shown(&self) -> Span;

    /// Where `item` lies.
    fn span_of(&self, item: &ItemKey) -> Option<Span>;

    /// Show `span`.
    fn go(&self, span: &Span) -> Told;

    /// Show today.
    fn today(&self) -> Told;

    /// Change the step.
    fn zoom(&self, to: &Zoom) -> Told;
}

/// Pattern: Mixin over a State object – a timeline.
pub trait OnTimeline: Mounted {
    /// The ONE accessor a component writes.
    fn window(&self) -> &dyn TimeWindow;

    /// Show `span`.
    fn go(&self, span: &Span) -> Told {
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

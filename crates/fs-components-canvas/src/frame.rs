//! What a frame gesture carries.
//!
//! Pattern: Value Object – the rule, the kind word and the gesture's two world points; the module decides what they mean.

use fs_components_form::view2d::{Bounds, Point};

use crate::{FrameKind, FrameRule};

/// The words of the arguments the form action receives (the wire form of a [`Frame`]).
pub mod frame_arg {
    /// The kind word.
    pub const KIND: &str = "kind";
    /// `box` or `segment`.
    pub const RULE: &str = "rule";
    /// Start, across.
    pub const X1: &str = "x1";
    /// Start, down.
    pub const Y1: &str = "y1";
    /// End, across.
    pub const X2: &str = "x2";
    /// End, down.
    pub const Y2: &str = "y2";
}

/// Pattern: Value Object – a drawn frame: kind, rule, start and end.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    rule: FrameRule,
    kind: FrameKind,
    start: Point,
    end: Point,
}

impl Frame {
    /// A frame of `kind` read by `rule` from `start` to `end`.
    #[must_use]
    pub fn new(rule: FrameRule, kind: FrameKind, start: Point, end: Point) -> Self {
        Self {
            rule,
            kind,
            start,
            end,
        }
    }

    /// How the points are read.
    #[must_use]
    pub fn rule(&self) -> FrameRule {
        self.rule
    }

    /// The kind word.
    #[must_use]
    pub fn kind(&self) -> &FrameKind {
        &self.kind
    }

    /// Where the gesture began.
    #[must_use]
    pub fn start(&self) -> Point {
        self.start
    }

    /// Where it ended.
    #[must_use]
    pub fn end(&self) -> Point {
        self.end
    }

    /// The box from start to end.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        Bounds::between(self.start, self.end)
    }

    /// The arguments of the form action, named by [`frame_arg`]: the points as exact decimals (the shortest text that reads
    /// back to the same number).
    #[must_use]
    pub fn arguments(&self) -> Vec<(&'static str, String)> {
        use fs_kernel_types::contract_name::CheckedName;
        vec![
            (frame_arg::KIND, self.kind.as_str().to_owned()),
            (frame_arg::RULE, self.rule.as_str().to_owned()),
            (frame_arg::X1, self.start.x().get().to_string()),
            (frame_arg::Y1, self.start.y().get().to_string()),
            (frame_arg::X2, self.end.x().get().to_string()),
            (frame_arg::Y2, self.end.y().get().to_string()),
        ]
    }
}

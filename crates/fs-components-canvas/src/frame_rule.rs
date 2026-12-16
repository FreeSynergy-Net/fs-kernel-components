//! How the two points of a frame gesture are read.
//!
//! Pattern: Value Object – a closed set of two data words: `box` (the bounding box from start to end: rectangle, ellipse) and
//! `segment` (start and end are the two POINTS of a line, not a box). The module decides what a kind makes of them.

/// Pattern: Value Object – the rule of a frame kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FrameRule {
    /// The bounding box from start to end.
    Box,
    /// The two points, start and end.
    Segment,
}

impl FrameRule {
    /// The rule of a data word; `None` for a word that is not one.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "box" => Some(Self::Box),
            "segment" => Some(Self::Segment),
            _ => None,
        }
    }

    /// The data word (the `rule` argument on the wire).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Segment => "segment",
        }
    }
}

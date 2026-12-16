//! Which way an item is ordered.
//!
//! Pattern: Value Object – a closed set of two: to the front, to the back (the module changes the layer).

/// Pattern: Value Object – the order asked for an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stacking {
    /// In front of all others.
    Front,
    /// Behind all others.
    Back,
}

impl Stacking {
    /// The data word (the `to` argument on the wire).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Back => "back",
        }
    }
}

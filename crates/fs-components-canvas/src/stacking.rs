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

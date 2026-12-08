//! The value a component is told to show.
//!
//! Pattern: Composite – a leaf carries the canonical text of its kind, a whole carries its parts as shown values again.
//! Whether it may be written is not part of the value: that is a state, told through `HasState`.

use fs_types::value_kind::{Canonical, PartName, ValueKindName};

use super::ItemKey;
use crate::state::Reason;

/// Pattern: Value Object – one value of one kind, checked at the edge by `ValueKind::check`.
#[derive(Clone, Debug)]
pub struct ShownValue {
    /// The kind of the value.
    pub kind: ValueKindName,
    /// What there is to show.
    pub content: Content,
}

/// Pattern: Composite – what there is to show. A closed set.
#[derive(Clone, Debug)]
pub enum Content {
    /// One checked leaf value.
    Leaf(Canonical),
    /// The parts of a whole.
    Whole(Vec<ShownPart>),
    /// A record held by its owner (a referred part).
    Referred(ItemKey),
    /// Several values (a part or field with more than one).
    Many(Vec<Content>),
    /// There is no value.
    Missing,
    /// There is a value, not for this reader (contract state `withheld`).
    Withheld(Reason),
}

/// Pattern: Value Object – one part of a shown whole.
#[derive(Clone, Debug)]
pub struct ShownPart {
    /// The name of the part in its whole.
    pub name: PartName,
    /// Its value.
    pub value: ShownValue,
}

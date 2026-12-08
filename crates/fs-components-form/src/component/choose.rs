//! The port that answers which component draws a value.
//!
//! Pattern: Registry with Null Object – value kind × role gives the one component; the family is the type parameter.

use std::sync::Arc;

use fs_types::value_kind::ValueKindName;

use super::ComponentRole;

/// Pattern: Value Object – the answer of the registry. A closed set.
#[derive(Debug)]
pub enum Choice<C: ?Sized> {
    /// The component made for this kind.
    Own(Arc<C>),
    /// The generic one of a whole kind (the Null Object), marked and listed.
    Stopgap(Arc<C>),
    /// A leaf kind nothing renders (`renders-none`): no silent fall back.
    Unrendered,
    /// A kind this reader does not know (`locked`).
    Unknown,
}

/// Pattern: Registry – implemented over the catalog; `C` is the family trait object (`dyn FlatComponent`, `dyn SceneComponent`).
pub trait ChooseComponent<C: ?Sized>: Send + Sync {
    /// The component for `kind` in `role`.
    fn choose(&self, kind: &ValueKindName, role: &ComponentRole) -> Choice<C>;
}

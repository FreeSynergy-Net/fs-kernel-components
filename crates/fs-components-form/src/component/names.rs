//! The names a component speaks of.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName` of fs-types) – parsed once at the edge, never a bare string.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

/// One name object: the shape is the same for all, only the checked form differs.
macro_rules! word_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                todo!("CV-3 body, after the trait review: {text}")
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}
pub(crate) use word_name;

word_name!(
    /// The catalog entry of a component (flat: the block name; scene: the scene component name).
    ComponentName
);
word_name!(
    /// A role in a family: flat `input`, `display`, `compact`, `cell` (ADR 0066 §4); scene `shown`, `handled`.
    ComponentRole
);
word_name!(
    /// A command slot a component can send from (the trigger words of [`crate::form_write::trigger`]; scene: a signal key).
    CommandSlot
);
word_name!(
    /// The identity of one item: the IRI of its record.
    ItemKey
);
word_name!(
    /// A place of a container: one of the `places` of its block.
    PlaceName
);
word_name!(
    /// A mode of CUT-modes (`read`, `edit`).
    ModeName
);

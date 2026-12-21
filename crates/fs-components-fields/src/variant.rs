//! How a basic type is entered: in its parts, or in one line.
//!
//! Pattern: Value Object naming a variant that lives INSIDE the kind ([`crate::BasicField::variant`]); the
//! rule is the kind's one rule in both. Which variant a form shows is chosen by the form's description.

/// The entry variants of a basic type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// One field per part (the default of the kind).
    #[default]
    Parts,
    /// The whole value typed or pasted into ONE field (compact forms).
    Line,
}

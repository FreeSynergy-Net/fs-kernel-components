//! The names of a canvas.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName` of fs-types) – parsed once at the edge, never a bare string.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, KindKey};

/// An icon by its freedesktop name (`edit-select`): the one `IconName` of fs-types, looked up in fs-icons, never drawn by the canvas.
pub use fs_kernel_types::IconName;

/// One name object: the shape is the same for all, and so is the word rule (the one of `KindKey`).
macro_rules! word_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                Ok(Self(KindKey::parse(text)?.as_str().to_owned()))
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

word_name!(
    /// A tool by name (`tool.select`): the shared name, used only as a name object.
    ToolName
);
word_name!(
    /// A kind of frame the owner declares (`rect`, `ellipse`, `line`): data of the bound module, never a list of the canvas.
    FrameKind
);
word_name!(
    /// A named argument of a slot report (`kind`, `x1`, `item`): the word the form action receives.
    ArgName
);
word_name!(
    /// A style of connector (`straight`, `bezier`): a word of `data/edges.toml`, the name of an `EdgeRoute` object.
    EdgeStyle
);

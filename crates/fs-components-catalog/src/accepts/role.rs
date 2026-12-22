//! The key `role` of a block (contract 0.20): what part of a window the block is. A host never keeps a list of block names for this;
//! it asks [`super::BlockSpec::role`]: a `frame` is a screen of the shell, a `state` is a block the window draws itself (a notice, an
//! empty page, a placeholder), a `composition` is a block the host puts together from other parts because no component draws it yet.
//! Not said = `element`, a block inside a frame.
//!
//! Pattern: Value Object (a closed word of the contract), read by a small parser as `mark` is.

use toml::Table;

use super::catalog::BlockSpec;
use super::codes::{AcceptsCode, keys};
use fs_kernel_types::coded::Coded;

/// What part of a window a block is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BlockRole {
    /// Not said: an element inside a frame, drawn by its component.
    #[default]
    Element,
    /// `frame`: a screen of the shell (`app-window`, `workbench`, `detail-page`).
    Frame,
    /// `state`: a block the window draws itself (`empty-state`, `partial-notice`, `skeleton`).
    State,
    /// `composition`: a block the host puts together from other parts until a component draws it (`sidebar`).
    Composition,
}

impl BlockRole {
    /// The word of the contract.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Element => "element",
            Self::Frame => "frame",
            Self::State => "state",
            Self::Composition => "composition",
        }
    }

    fn from_key(word: &str) -> Option<Self> {
        [Self::Element, Self::Frame, Self::State, Self::Composition]
            .into_iter()
            .find(|r| r.key() == word)
    }
}

impl BlockSpec {
    /// What part of a window this block is (key `role`).
    #[must_use]
    pub fn role(&self) -> BlockRole {
        self.role
    }
}

/// `role`: absent = `element`; else one of `element`, `frame`, `state`, `composition`. Anything else is `layout-invalid` with field `role`.
pub(super) fn read_role(
    block: &str,
    body: &Table,
    problems: &mut Vec<Coded<AcceptsCode>>,
) -> BlockRole {
    let Some(value) = body.get("role") else {
        return BlockRole::default();
    };
    value
        .as_str()
        .and_then(BlockRole::from_key)
        .unwrap_or_else(|| {
            problems.push(
                Coded::new(AcceptsCode::LayoutInvalid)
                    .with_text(keys::BLOCK, block)
                    .with_text(keys::FIELD, "role"),
            );
            BlockRole::default()
        })
}

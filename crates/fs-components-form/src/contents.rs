//! The bytes behind a content reference: the port [`Contents`] and its null object [`NoContents`].
//!
//! Pattern: Port with Null object – a block that draws a picture, a sound or a file holds only the REFERENCE the form gives (the
//! channel `media`); the host resolves it with its own accessor and hands back the bytes. A block never opens a path or fetches an
//! address itself, so what may be read stays the host's decision. [`NoContents`] resolves nothing, so a host without content needs
//! no special case.

use std::fmt::Debug;

/// Pattern: Port – the host's accessor for the content a record refers to.
pub trait Contents: Send + Sync + Debug {
    /// The bytes behind `reference` (the value of a channel `media`); `None` when the host has none for it (unknown, not allowed,
    /// not there yet). The caller says "nothing to show"; it never tries another way to fetch.
    fn content(&self, reference: &str) -> Option<Vec<u8>>;
}

/// The null object: nothing is ever resolved.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoContents;

impl Contents for NoContents {
    fn content(&self, _reference: &str) -> Option<Vec<u8>> {
        None
    }
}

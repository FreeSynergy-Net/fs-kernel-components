//! The bytes behind a content reference: the port [`Contents`], what it answers ([`ContentOutcome`]) and its null object [`NoContents`].
//!
//! Pattern: Port with Null object – a block that draws a picture, a sound or a file holds only the REFERENCE the form gives (the
//! channel `media`, read once into a [`Reference`] at the edge); the host resolves it with its own accessor and answers with a
//! [`ContentOutcome`]. A block never opens a path or fetches an address itself, so what may be read stays the host's decision.
//! [`NoContents`] answers "not available", so a host without content needs no special case.

use fs_kernel_types::Reference;
use std::fmt::Debug;

/// Pattern: Value object (State of an answer) – what the host says to a question for the content of a reference. The cases are
/// told apart because a person is told different things (and "refused" never says why).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentOutcome {
    /// The bytes.
    Bytes(Vec<u8>),
    /// The host knows no content for the reference (unknown, or not there yet).
    Missing,
    /// The host does not hand this content out (rights, policy). The reason stays with the host.
    Refused,
    /// The host holds it but will not hand it over because it is too big.
    TooLarge,
    /// The host has no content accessor at all.
    NotAvailable,
}

/// Pattern: Port – the host's accessor for the content a record refers to.
pub trait Contents: Send + Sync + Debug {
    /// The answer of the host for `reference` (the value of a channel `media`). The caller shows the matching sentence; it never
    /// tries another way to fetch.
    fn content(&self, reference: &Reference) -> ContentOutcome;
}

/// The null object: the host has no content accessor.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoContents;

impl Contents for NoContents {
    fn content(&self, _reference: &Reference) -> ContentOutcome {
        ContentOutcome::NotAvailable
    }
}

//! A closed list of candidates, narrowed by typing.
//!
//! Pattern: Strategy – the fixed-list kind of [`Candidates`]: the list and its names are data given in; nothing is kept here.

use fs_kernel_types::value_kind::Written;
use fs_kernel_types::{Page, PageCursor};

use super::chooses_from::Candidates;
use crate::component::ItemKey;

/// Pattern: Strategy – candidates from a list known up front: each is an [`ItemKey`] with the name a person types against.
/// Typing keeps the entries whose name holds the text (case ignored); the answer comes in pages of `page` entries.
#[derive(Clone, Debug)]
pub struct FixedCandidates {
    entries: Vec<(ItemKey, Written)>,
    page: usize,
}

impl FixedCandidates {
    /// The `entries` (item, the name typed against), in order, `page` entries to a page (at least one).
    #[must_use]
    pub fn new(entries: Vec<(ItemKey, Written)>, page: usize) -> Self {
        Self {
            entries,
            page: page.max(1),
        }
    }

    /// How many entries the list holds, typed against or not.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the list holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Candidates for FixedCandidates {
    fn find(&self, typed: &Written, from: Option<&PageCursor>) -> Page<ItemKey> {
        let needle = typed.as_str().trim().to_lowercase();
        let hits: Vec<&ItemKey> = self
            .entries
            .iter()
            .filter(|(_, name)| needle.is_empty() || name.as_str().to_lowercase().contains(&needle))
            .map(|(item, _)| item)
            .collect();
        // a cursor we did not give reads as the start
        let start = from
            .and_then(|cursor| cursor.0.parse::<usize>().ok())
            .unwrap_or(0)
            .min(hits.len());
        let end = (start + self.page).min(hits.len());
        Page {
            items: hits[start..end]
                .iter()
                .map(|item| (*item).clone())
                .collect(),
            next: (end < hits.len()).then(|| PageCursor(end.to_string())),
        }
    }
}

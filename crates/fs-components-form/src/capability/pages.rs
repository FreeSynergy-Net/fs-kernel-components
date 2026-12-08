//! Loading a long set in pages.
//!
//! Pattern: Mixin over a State object, with a Strategy for the source – cursor, total and the position live in [`Paging`].

use std::sync::{Arc, Mutex};

use fs_types::{Page, PageCursor};

use super::Told;
use crate::component::{ItemKey, Mounted, ViewState};
use crate::load_state::Load;

/// Pattern: Value Object – how many there are in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Total {
    /// The source knows.
    Known(usize),
    /// It does not say.
    Unknown,
}

/// Pattern: Strategy – where the pages of a set come from.
pub trait PageSource: Send + Sync {
    /// At most `limit` items from `from` on.
    fn page(&self, from: Option<&PageCursor>, limit: usize) -> Page<ItemKey>;
}

/// What [`Paging`] keeps.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
struct Loaded {
    next: Option<PageCursor>,
    load: Load,
}

/// Pattern: State – how far a set is loaded, written once for every component.
#[expect(dead_code, reason = "read by the bodies (CV-3d)")]
pub struct Paging {
    source: Arc<dyn PageSource>,
    loaded: Mutex<Loaded>,
}

impl Paging {
    /// Nothing loaded yet.
    pub fn new(source: Arc<dyn PageSource>) -> Self {
        Self {
            source,
            loaded: Mutex::new(Loaded {
                next: None,
                load: Load::Loading,
            }),
        }
    }

    /// Where loading stands (loading, partial, done).
    pub fn load(&self) -> Load {
        todo!("CV-3d body")
    }

    /// How many in all.
    pub fn total(&self) -> Total {
        todo!("CV-3d body")
    }

    /// Load the next page; `NotYet` while it is under way.
    pub fn load_more(&self) -> Told {
        todo!("CV-3d body")
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        todo!("CV-3d body")
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        todo!("CV-3d body: {view:?}")
    }
}

/// Pattern: Mixin over a State object – paging.
pub trait Pages: Mounted {
    /// The ONE accessor a component writes.
    fn paging(&self) -> &Paging;

    /// Load the next page.
    fn load_more(&self) -> Told {
        self.paging().load_more()
    }
}
